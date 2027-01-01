package com.xsiaxarx.mobile.model

import org.json.JSONArray
import org.json.JSONObject
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.OutputStreamWriter
import java.net.HttpURLConnection
import java.net.URL

data class LoginResult(
    val token: String,
    val user: AuthenticatedUser,
    val roles: List<BackendRoleItem>
)

data class AdminDashboardPayload(
    val counts: AdminCounts,
    val parity: List<ProgressMetric>,
    val events: List<SystemEventItem>
)

data class InstitutionDashboardPayload(
    val totals: InstitutionTotals,
    val trend: List<DualChartPoint>,
    val scorecards: List<ProgramScorecardItem>
)

data class LecturerDashboardPayload(
    val totals: LecturerTotals,
    val trend: List<DualChartPoint>,
    val topCourses: List<TopCourseItem>,
    val classes: List<TeachingClassItem>
)

data class StudentDashboardPayload(
    val metrics: StudentMetrics,
    val trend: List<SemesterPoint>,
    val history: List<SemesterHistoryRow>,
    val advisers: List<AdviserInfo>
)

data class UnitDashboardPayload(
    val unitName: String,
    val unitCode: String,
    val students: Int,
    val avgGpa: Double,
    val lecturers: Int,
    val ratio: Double,
    val health: List<ProgressMetric>
)

class ApiException(val statusCode: Int, override val message: String) : Exception(message)

/**
 * Pure JDK HTTP client (HttpURLConnection + org.json) — zero third-party networking deps.
 * Connects directly to the Rust Salvo API (/api/v1) using the user's Bearer JWT.
 */
object SiakaApiClient {
    private const val CONNECT_TIMEOUT_MS = 10_000
    private const val READ_TIMEOUT_MS = 20_000

    private fun requestJson(
        apiBaseUrl: String,
        path: String,
        method: String = "GET",
        token: String? = null,
        body: JSONObject? = null
    ): Any {
        val base = apiBaseUrl.trimEnd('/')
        val cleanPath = path.trimStart('/')
        val conn = (URL("$base/$cleanPath").openConnection() as HttpURLConnection).apply {
            requestMethod = method
            connectTimeout = CONNECT_TIMEOUT_MS
            readTimeout = READ_TIMEOUT_MS
            setRequestProperty("Accept", "application/json")
            if (token != null) setRequestProperty("Authorization", "Bearer $token")
            if (body != null) {
                doOutput = true
                setRequestProperty("Content-Type", "application/json")
                OutputStreamWriter(outputStream, Charsets.UTF_8).use { it.write(body.toString()) }
            }
        }
        val code = conn.responseCode
        val stream = if (code in 200..299) conn.inputStream else conn.errorStream
        val text = stream?.let { BufferedReader(InputStreamReader(it, Charsets.UTF_8)).use(BufferedReader::readText) } ?: ""
        conn.disconnect()

        if (code !in 200..299) {
            val msg = parseErrorMessage(text, "HTTP $code")
            throw ApiException(code, msg)
        }
        if (text.isBlank()) return JSONObject()
        val trimmed = text.trim()
        return if (trimmed.startsWith("[")) JSONArray(trimmed) else JSONObject(trimmed)
    }

    private fun parseErrorMessage(text: String, fallback: String): String {
        return try {
            val obj = JSONObject(text)
            for (k in listOf("brief", "message", "detail")) {
                val v = obj.optString(k, "")
                if (v.isNotBlank()) return v
            }
            val nested = obj.optJSONObject("error")
            if (nested != null) {
                for (k in listOf("brief", "message", "detail")) {
                    val v = nested.optString(k, "")
                    if (v.isNotBlank()) return v
                }
            }
            fallback
        } catch (_: Exception) {
            fallback
        }
    }

    private fun unwrapObject(any: Any): JSONObject {
        val obj = any as? JSONObject ?: return JSONObject()
        return obj.optJSONObject("data") ?: obj
    }

    private fun unwrapArray(any: Any): JSONArray {
        return when (any) {
            is JSONArray -> any
            is JSONObject -> any.optJSONArray("data") ?: JSONArray()
            else -> JSONArray()
        }
    }

    fun login(apiBaseUrl: String, email: String, password: String): LoginResult {
        val payload = JSONObject()
            .put("email", email.trim())
            .put("password", password)
        val raw = requestJson(apiBaseUrl, "login", method = "POST", body = payload) as JSONObject
        val token = raw.optString("token", "")
        if (token.isBlank()) throw ApiException(500, "Server did not return a session token")
        val u = raw.getJSONObject("user")
        val user = AuthenticatedUser(
            id = u.optString("id"),
            name = u.optString("name").ifBlank { email },
            email = u.optString("email", email),
            individualId = u.optString("individual_id").takeIf { it.isNotBlank() && it != "null" },
            currentRoleId = u.optString("current_role_id").takeIf { it.isNotBlank() && it != "null" }
        )
        val rolesArr = u.optJSONArray("roles") ?: JSONArray()
        val roles = (0 until rolesArr.length()).map { idx ->
            val r = rolesArr.getJSONObject(idx)
            val rName = r.optString("name", "User")
            val rType = r.optString("roleable_type").takeIf { it.isNotBlank() && it != "null" }
            BackendRoleItem(
                id = r.optString("id"),
                name = rName,
                mappedRole = UserRole.fromBackendName(rName, rType),
                roleableId = r.optString("roleable_id").takeIf { it.isNotBlank() && it != "null" },
                roleableType = rType,
                institutionId = r.optString("institution_id").takeIf { it.isNotBlank() && it != "null" },
                unitId = r.optString("unit_id").takeIf { it.isNotBlank() && it != "null" }
            )
        }
        return LoginResult(token = token, user = user, roles = roles)
    }

    fun setCurrentRole(apiBaseUrl: String, token: String, roleId: String) {
        requestJson(apiBaseUrl, "user/set_current_role/$roleId", method = "POST", token = token)
    }

    fun resolveStaffUnitAndInstitution(apiBaseUrl: String, token: String, staffId: String): Pair<String?, String?> {
        val staff = unwrapObject(requestJson(apiBaseUrl, "institution/master/staffes/$staffId", token = token))
        val unitId = staff.optString("unit_id").takeIf { it.isNotBlank() && it != "null" } ?: return null to null
        val unit = unwrapObject(requestJson(apiBaseUrl, "institution/master/units/$unitId", token = token))
        val instId = unit.optString("institution_id").takeIf { it.isNotBlank() && it != "null" }
        return unitId to instId
    }

    fun fetchAdminDashboard(apiBaseUrl: String, token: String): AdminDashboardPayload {
        val d = unwrapObject(requestJson(apiBaseUrl, "charts/administrator", token = token))
        val c = d.optJSONObject("counts") ?: JSONObject()
        val counts = AdminCounts(
            individuals = c.optInt("individuals"),
            users = c.optInt("users"),
            roles = c.optInt("roles"),
            permissions = c.optInt("permissions"),
            institutions = c.optInt("institutions"),
            units = c.optInt("units"),
            students = c.optInt("students"),
            lecturers = c.optInt("lecturers"),
            courses = c.optInt("courses"),
            teaches = c.optInt("teaches"),
            studentActivities = c.optInt("studentActivities"),
            detailActivities = c.optInt("detailActivities"),
            candidates = c.optInt("candidates"),
            archives = c.optInt("archives")
        )
        val sys = d.optJSONObject("system") ?: JSONObject()
        val parityArr = sys.optJSONArray("feederParity") ?: JSONArray()
        val parity = if (parityArr.length() > 0) {
            (0 until minOf(parityArr.length(), 4)).map { i ->
                val p = parityArr.getJSONObject(i)
                val pct = p.optDouble("pct", p.optDouble("rate", 0.0)).coerceIn(0.0, 100.0)
                ProgressMetric(
                    label = p.optString("label", p.optString("name", "Table")),
                    fraction = (pct / 100.0).toFloat(),
                    percentText = String.format("%.1f%%", pct)
                )
            }
        } else {
            // Honest live database coverage metrics when feederParity array is empty
            listOf(
                ProgressMetric("Students / Individuals", (counts.students.toFloat() / maxOf(counts.individuals, 1)).coerceIn(0f, 1f), "${counts.students}"),
                ProgressMetric("Detail Activities", (counts.detailActivities.toFloat() / maxOf(counts.detailActivities, 1)).coerceIn(0f, 1f), "${counts.detailActivities}"),
                ProgressMetric("Institutions Tracked", 1f, "${counts.institutions}")
            )
        }
        val events = listOf(
            SystemEventItem("ev1", "Active User Directory", "${counts.users} accounts · ${counts.roles} roles", "LIVE", true),
            SystemEventItem("ev2", "Academic Records", "${counts.studentActivities} semesters · ${counts.courses} courses", "SYNCED", true),
            SystemEventItem("ev3", "Archives & Candidates", "${counts.archives} archives · ${counts.candidates} candidates", "OK", true)
        )
        return AdminDashboardPayload(counts = counts, parity = parity, events = events)
    }

    fun fetchInstitutionDashboard(apiBaseUrl: String, token: String, institutionId: String): InstitutionDashboardPayload {
        val d = unwrapObject(requestJson(apiBaseUrl, "charts/institution/$institutionId", token = token))
        val t = d.optJSONObject("totals") ?: JSONObject()
        val s = d.optJSONObject("summary") ?: JSONObject()
        val progsArr = d.optJSONArray("programs") ?: JSONArray()
        val scorecards = (0 until progsArr.length()).map { i ->
            val p = progsArr.getJSONObject(i)
            val ratio = p.optDouble("studentLecturerRatio", 0.0)
            val ideal = ratio > 0.0 && ratio <= 30.0
            ProgramScorecardItem(
                name = p.optString("name", "-"),
                students = p.optInt("students"),
                activeStudents = p.optInt("activeStudents"),
                ratio = if (ratio > 0.0) String.format("1:%.1f", ratio) else "-",
                gpa = p.optDouble("gpa", 0.0),
                lecturers = p.optInt("lecturers"),
                ideal = ideal
            )
        }
        val topProg = scorecards.maxByOrNull { it.gpa }
        val graduated = findStatusValue(s.optJSONArray("studentsByStatus"), "lulus")
        val totals = InstitutionTotals(
            institutionId = d.optString("institutionId", institutionId),
            institutionName = d.optString("institutionName", "-"),
            totalStudents = t.optInt("students", s.optInt("students")),
            activeStudents = t.optInt("activeStudents"),
            graduatedStudents = graduated,
            candidates = s.optInt("candidates"),
            programs = t.optInt("programs", scorecards.size),
            idealPrograms = scorecards.count { it.ideal },
            lecturers = t.optInt("lecturers"),
            courses = t.optInt("courses"),
            activities = s.optInt("activities"),
            ratio = t.optDouble("studentLecturerRatio", 0.0),
            gpa = t.optDouble("gpa", 0.0),
            topProgramName = topProg?.name ?: "-",
            topProgramGpa = topProg?.gpa ?: 0.0
        )

        val gpaObj = d.optJSONObject("gpaTrend") ?: JSONObject()
        val cats = gpaObj.optJSONArray("categories") ?: JSONArray()
        val gpaVals = gpaObj.optJSONArray("series")?.optJSONObject(0)?.optJSONArray("values") ?: JSONArray()
        val stdTrendObj = d.optJSONObject("studentTrend") ?: JSONObject()
        val stdSeries = stdTrendObj.optJSONArray("series") ?: JSONArray()
        val start = maxOf(0, cats.length() - 5)
        val rawStdTotals = (start until cats.length()).map { i ->
            var sum = 0.0
            for (si in 0 until stdSeries.length()) {
                sum += stdSeries.optJSONObject(si)?.optJSONArray("values")?.optDouble(i, 0.0) ?: 0.0
            }
            sum
        }
        val maxStd = maxOf(rawStdTotals.maxOrNull() ?: 1.0, 1.0)
        val trend = (start until cats.length()).mapIndexed { offset, i ->
            val gpaVal = gpaVals.optDouble(i, 0.0).coerceIn(0.0, 4.0)
            val label = cats.optString(i).takeLast(4)
            DualChartPoint(
                label = label,
                firstFraction = (rawStdTotals[offset] / maxStd).toFloat().coerceIn(0.08f, 1f),
                secondFraction = (gpaVal / 4.0).toFloat().coerceIn(0.08f, 1f)
            )
        }
        return InstitutionDashboardPayload(totals = totals, trend = trend, scorecards = scorecards)
    }

    private fun findStatusValue(arr: JSONArray?, keyword: String): Int {
        if (arr == null) return 0
        for (i in 0 until arr.length()) {
            val o = arr.optJSONObject(i) ?: continue
            if (o.optString("name").lowercase().contains(keyword)) {
                return o.optDouble("value", 0.0).toInt()
            }
        }
        return 0
    }

    fun fetchLecturerDashboard(apiBaseUrl: String, token: String, lecturerId: String): LecturerDashboardPayload {
        val d = unwrapObject(requestJson(apiBaseUrl, "charts/lecturer/$lecturerId", token = token))
        val t = d.optJSONObject("totals") ?: JSONObject()
        val totals = LecturerTotals(
            code = d.optString("code", "-"),
            name = d.optString("name", "-"),
            classes = t.optInt("classes"),
            credits = t.optDouble("credits"),
            planned = t.optInt("planned"),
            realized = t.optInt("realized"),
            completionRate = t.optInt("completionRate"),
            coursesTaught = t.optInt("coursesTaught"),
            academicAdvisees = t.optInt("academicAdvisees")
        )
        val yearly = d.optJSONArray("yearlyTrend") ?: JSONArray()
        val sliceStart = maxOf(0, yearly.length() - 5)
        var maxSessions = 1
        for (i in sliceStart until yearly.length()) {
            val y = yearly.getJSONObject(i)
            maxSessions = maxOf(maxSessions, y.optInt("planned"), y.optInt("realized"))
        }
        val trend = (sliceStart until yearly.length()).map { i ->
            val y = yearly.getJSONObject(i)
            val yn = y.optString("yearName", "-").replace(" ", "")
            DualChartPoint(
                label = yn.takeLast(6),
                firstFraction = (y.optInt("planned").toFloat() / maxSessions).coerceIn(0.06f, 1f),
                secondFraction = (y.optInt("realized").toFloat() / maxSessions).coerceIn(0.06f, 1f)
            )
        }
        val topArr = d.optJSONArray("mostTaughtCourses") ?: JSONArray()
        val topCourses = (0 until minOf(topArr.length(), 8)).map { i ->
            val o = topArr.getJSONObject(i)
            TopCourseItem(name = o.optString("name", "-"), count = o.optDouble("value", 0.0).toInt())
        }
        val teachArr = runCatching {
            unwrapArray(requestJson(apiBaseUrl, "academic/campaign/transaction/teaches/lecturer/$lecturerId", token = token))
        }.getOrDefault(JSONArray())
        val classes = (0 until teachArr.length()).map { i ->
            val cls = teachArr.getJSONObject(i)
            val tid = cls.optString("teach_id", "")
            val cCode = cls.optString("course_code", "-")
            val cName = cls.optString("course_name").ifBlank { cls.optString("teach_name", "-") }
            val section = cls.optString("class_alphabet_code").ifBlank { cls.optString("class_name", "-") }
            val yearName = cls.optString("academic_year_name", "-")
            val actName = cls.optString("activity_name", "")
            val planning = cls.optInt("planning", 0)
            val realization = cls.optInt("realization", 0)
            val credits = cls.optDouble("credit", cls.optDouble("course_total_credit", 0.0))
            val pinSource = tid.replace("-", "").take(6).uppercase().ifBlank { "SIAKA" }
            TeachingClassItem(
                code = cCode,
                section = section,
                title = cName,
                schedule = yearName,
                room = actName.ifBlank { cls.optString("role_name", "-") },
                realizedSessions = realization,
                plannedSessions = planning,
                qrPin = pinSource,
                locked = false,
                teachId = tid,
                credits = credits
            )
        }
        return LecturerDashboardPayload(totals = totals, trend = trend, topCourses = topCourses, classes = classes)
    }

    fun fetchStudentDashboard(apiBaseUrl: String, token: String, studentId: String): StudentDashboardPayload {
        val d = unwrapObject(requestJson(apiBaseUrl, "charts/student/$studentId", token = token))
        val rec = runCatching {
            unwrapObject(requestJson(apiBaseUrl, "academic/student/master/students/$studentId", token = token))
        }.getOrNull()
        val t = d.optJSONObject("totals") ?: JSONObject()
        val metrics = StudentMetrics(
            studentId = studentId,
            nim = d.optString("code", rec?.optString("code") ?: "-"),
            fullName = d.optString("name", rec?.optString("name") ?: "-"),
            program = rec?.optString("unit_name")?.takeIf { it.isNotBlank() && it != "null" } ?: "-",
            period = t.optString("bestSemesterLabel").takeIf { it.isNotBlank() && it != "null" } ?: "Current",
            ipk = String.format("%.2f", t.optDouble("latestIpk", 0.0)),
            ips = String.format("%.2f", t.optDouble("latestIps", 0.0)),
            totalSks = t.optDouble("cumulativeSks", 0.0).toInt(),
            semesterSks = t.optDouble("latestSemesterSks", 0.0).toInt(),
            semesterCount = t.optInt("semesterCount"),
            adviserCount = t.optInt("adviserCount")
        )
        val trendArr = d.optJSONArray("trend") ?: JSONArray()
        val trend = (maxOf(0, trendArr.length() - 5) until trendArr.length()).map { i ->
            val p = trendArr.getJSONObject(i)
            SemesterPoint(
                label = p.optString("label", "S${i + 1}").takeLast(5),
                ips = p.optDouble("ips", 0.0).toFloat(),
                ipk = p.optDouble("ipk", 0.0).toFloat()
            )
        }
        val actArr = runCatching {
            unwrapArray(requestJson(apiBaseUrl, "academic/student/campaign/student-activities?student_id=$studentId&page=1&page_size=25", token = token))
        }.getOrDefault(JSONArray())
        val history = (0 until actArr.length()).map { i ->
            val a = actArr.getJSONObject(i)
            SemesterHistoryRow(
                period = a.optString("academic_year_name").ifBlank { a.optString("name", "-") },
                credits = a.optInt("total_credit"),
                ips = String.format("%.2f", a.optDouble("cumulative_index", 0.0)),
                ipk = String.format("%.2f", a.optDouble("grand_cumulative_index", 0.0)),
                status = a.optString("status_name", "-"),
                locked = a.optBoolean("is_lock", false)
            )
        }
        return StudentDashboardPayload(metrics = metrics, trend = trend, history = history, advisers = emptyList())
    }

    fun fetchUnitDashboard(apiBaseUrl: String, token: String, unitId: String): UnitDashboardPayload {
        val d = unwrapObject(requestJson(apiBaseUrl, "charts/unit/$unitId", token = token))
        val dash = d.optJSONObject("dashboard") ?: d
        val students = dash.optInt("students", dash.optInt("total_students", 0))
        val avgGpa = dash.optDouble("gpa", dash.optDouble("avg_gpa", 0.0))
        val lecturers = dash.optInt("lecturers", dash.optInt("total_lecturers", 0))
        val ratio = if (lecturers > 0) students.toDouble() / lecturers else 0.0
        val active = dash.optInt("active_students", dash.optInt("activeStudents", students))
        val health = listOf(
            ProgressMetric("Active Students", if (students > 0) (active.toFloat() / students).coerceIn(0f, 1f) else 0f, "$active / $students"),
            ProgressMetric("Average GPA (4.0)", (avgGpa / 4.0).toFloat().coerceIn(0f, 1f), String.format("%.2f", avgGpa))
        )
        return UnitDashboardPayload(
            unitName = dash.optString("name", "-"),
            unitCode = dash.optString("code", "-"),
            students = students,
            avgGpa = avgGpa,
            lecturers = lecturers,
            ratio = ratio,
            health = health
        )
    }
}
