// Navigation per role, as data. The old client had one JSX component per role
// (administrator alone is 2,364 lines); data keeps the shell, the command
// palette and the active-item logic on a single source of truth.
import { ADMIN_RESOURCES, adminUrl } from './admin-resources';
import { getDashboardPathForRole, type DashboardContext } from './roles';

export type IconName = 'user' | 'users' | 'book' | 'graduation' | 'lock' | 'unlock' | 'printer' | 'home' | 'chalkboard' | 'library' | 'clipboard' | 'tags' | 'qrcode';

export interface MenuItem {
  id: string;
  href: string;
  /** i18n key (see src/i18n). */
  labelKey: string;
  icon: IconName;
  /** Match only this exact path (default: this path and everything under it). */
  exact?: boolean;
  /** Section heading(s) in the navigation, outermost first (i18n keys). */
  group?: string[];
}

export interface NavItemNode {
  kind: 'item';
  item: MenuItem;
}

export interface NavGroupNode {
  kind: 'group';
  /** Stable key formed by joining group path segments with '|', e.g. 'ad.academic|ad.course'. */
  key: string;
  /** i18n key for this group's heading. */
  labelKey: string;
  /** Nesting depth (0 = top-level group, 1 = subgroup). */
  depth: number;
  children: NavNode[];
  /** Total leaf MenuItem count inside this group (including nested subgroups). */
  count: number;
}

export type NavNode = NavItemNode | NavGroupNode;

export const CHANGE_PASSWORD_PATH = '/account/change-password';

const changePassword: MenuItem = {
  id: 'change-password',
  href: CHANGE_PASSWORD_PATH,
  labelKey: 'au.ubahKataSandi',
  icon: 'lock',
};

const DASHBOARD_LABEL: Record<string, string> = {
  administrator: 'menu.administrator.adminDashboard',
  rectorat: 'menu.rectorat.executiveDashboard',
  course_department: 'menu.courseDepartment.departmentDashboard',
  candidate: 'menu.candidate.candidateDashboard',
};

/** Keep the items of one group together (groups in order of first appearance, items in registry order). */
export function groupAdminItems(items: MenuItem[]): MenuItem[] {
  const order: string[] = [];
  const by = new Map<string, MenuItem[]>();
  for (const it of items) {
    const g = (it.group ?? []).join('|');
    if (!by.has(g)) { by.set(g, []); order.push(g); }
    by.get(g)!.push(it);
  }
  return order.flatMap((g) => by.get(g)!);
}

/**
 * Turn a flat `MenuItem[]` list into a hierarchical tree using each item's `group` path.
 * Ungrouped items remain top-level `NavItemNode`s; grouped items are nested in order of first appearance.
 */
export function buildNavTree(items: MenuItem[]): NavNode[] {
  const roots: NavNode[] = [];
  const groups = new Map<string, NavGroupNode>();

  for (const item of items) {
    const path = item.group?.filter(Boolean) ?? [];
    if (path.length === 0) {
      roots.push({ kind: 'item', item });
      continue;
    }

    let container = roots;
    let prefix = '';
    for (let depth = 0; depth < path.length; depth++) {
      const seg = path[depth];
      prefix = prefix ? `${prefix}|${seg}` : seg;
      let node = groups.get(prefix);
      if (!node) {
        node = { kind: 'group', key: prefix, labelKey: seg, depth, children: [], count: 0 };
        groups.set(prefix, node);
        container.push(node);
      }
      node.count += 1;
      container = node.children;
    }
    container.push({ kind: 'item', item });
  }

  return roots;
}

/** Keys of every ancestor nav group that contains an active item for `pathname`. */
export function activeGroupKeys(nodes: NavNode[], pathname: string): Set<string> {
  const out = new Set<string>();
  const visit = (list: NavNode[], ancestors: string[]): void => {
    for (const n of list) {
      if (n.kind === 'item') {
        if (isMenuItemActive(n.item, pathname)) {
          for (const k of ancestors) out.add(k);
        }
      } else {
        visit(n.children, [...ancestors, n.key]);
      }
    }
  };
  visit(nodes, []);
  return out;
}

/**
 * Menu for an active role (a key from normalizeRoleName). Roles whose full
 * menus are not ported yet get their dashboard plus change-password.
 */
export function getMenuForRole(roleKey: string, ctx: DashboardContext = {}): MenuItem[] {
  const home = getDashboardPathForRole(roleKey, ctx);

  switch (roleKey) {
    case 'student':
      return [
        { id: 'profile', href: home, labelKey: 'menu.student.dashboardProfile', icon: 'user', exact: true },
        { id: 'advisers', href: '/student/academic/student/adviser', labelKey: 'menu.student.academicAdvisers', icon: 'users' },
        { id: 'activities', href: '/student/academic/student/campaign/activity', labelKey: 'menu.student.academicActivities', icon: 'book' },
        { id: 'attendance-scan', href: '/student/academic/student/campaign/attendance/scan', labelKey: 'menu.student.attendanceScan', icon: 'qrcode' },
        { id: 'directory', href: '/student/academic/student/master', labelKey: 'menu.student.admittedStudents', icon: 'graduation' },
        changePassword,
      ];
    case 'lecturer':
      return [
        { id: 'profile', href: home, labelKey: 'menu.lecturer.lecturerProfile', icon: 'user', exact: true },
        { id: 'teach', href: '/lecturer/academic/campaign/transaction/teach', labelKey: 'menu.lecturer.teachingActivities', icon: 'chalkboard' },
        changePassword,
      ];
    case 'course_department':
      // Kepala and Staff Program Studi share one area; the API scopes the data to their unit.
      return [
        { id: 'dashboard', href: home, labelKey: 'menu.courseDepartment.departmentDashboard', icon: 'home', exact: true },
        { id: 'students', href: '/course-department/academic/student/master/student', labelKey: 'menu.courseDepartment.studentDirectory', icon: 'graduation' },
        { id: 'activities', href: '/course-department/academic/student/campaign/activity', labelKey: 'menu.courseDepartment.studentActivity', icon: 'book' },
        { id: 'lecturers', href: '/course-department/academic/lecturer/master/lecturer', labelKey: 'menu.courseDepartment.lecturerDirectory', icon: 'chalkboard' },
        { id: 'courses', href: '/course-department/academic/course/master/course', labelKey: 'menu.courseDepartment.courseDirectory', icon: 'library' },
        { id: 'curricula', href: '/course-department/academic/course/master/curriculum', labelKey: 'menu.courseDepartment.curriculumDirectory', icon: 'clipboard' },
        { id: 'class-codes', href: '/course-department/academic/campaign/transaction/class-code', labelKey: 'menu.courseDepartment.classCodeDirectory', icon: 'tags' },
        { id: 'semesters', href: '/course-department/academic/campaign/transaction/activity', labelKey: 'menu.courseDepartment.activityDirectory', icon: 'book' },
        { id: 'teaches', href: '/course-department/academic/campaign/transaction/teach', labelKey: 'menu.courseDepartment.teachDirectory', icon: 'chalkboard' },
        { id: 'grades', href: '/course-department/academic/campaign/transaction/grade', labelKey: 'menu.courseDepartment.gradeDirectory', icon: 'graduation' },
        { id: 'advisers-academic', href: '/course-department/academic/student/adviser', labelKey: 'menu.courseDepartment.adviserDirectory', icon: 'users' },
        { id: 'final-assignment', href: '/course-department/academic/student/final-assignment/transaction/submission', labelKey: 'menu.courseDepartment.finalAssignmentDirectory', icon: 'graduation' },
        { id: 'staff', href: '/course-department/institution/master/staff', labelKey: 'menu.courseDepartment.staffDirectory', icon: 'users' },
        changePassword,
      ];
    case 'rectorat':
      // Read-only institution area; the API scopes the data to the caller's institution.
      return [
        { id: 'dashboard', href: home, labelKey: 'menu.rectorat.facultiesDepartments', icon: 'home', exact: true },
        { id: 'students', href: `${home}/student`, labelKey: 'menu.rectorat.studentList', icon: 'graduation' },
        { id: 'student-activities', href: `${home}/student-activity`, labelKey: 'menu.rectorat.studentActivityList', icon: 'book' },
        { id: 'lecturers', href: `${home}/lecturer`, labelKey: 'menu.rectorat.lecturerList', icon: 'chalkboard' },
        { id: 'courses', href: `${home}/course`, labelKey: 'menu.rectorat.courseList', icon: 'library' },
        { id: 'curricula', href: `${home}/curriculum`, labelKey: 'menu.rectorat.curriculumList', icon: 'clipboard' },
        { id: 'activities', href: `${home}/activity`, labelKey: 'menu.rectorat.activityUnitList', icon: 'book' },
        { id: 'class-codes', href: `${home}/class-code`, labelKey: 'menu.rectorat.classCodeUnitList', icon: 'tags' },
        { id: 'teaches', href: `${home}/teach`, labelKey: 'menu.rectorat.teachActivityList', icon: 'chalkboard' },
        { id: 'candidates', href: `${home}/candidate`, labelKey: 'menu.rectorat.candidateList', icon: 'users' },
        { id: 'employees', href: `${home}/employee`, labelKey: 'menu.rectorat.employees', icon: 'users' },
        { id: 'feeder', href: `${home}/feeder`, labelKey: 'rt.feeder', icon: 'library' },
        { id: 'staff', href: `${home}/staff`, labelKey: 'menu.rectorat.staff', icon: 'users' },
        { id: 'grades', href: `${home}/grade`, labelKey: 'menu.rectorat.gradeUnitList', icon: 'graduation' },
        changePassword,
      ];
    case 'administrator':
      // Master and reference data come from the CRUD registry; areas appear here as they are ported.
      return [
        { id: 'dashboard', href: home, labelKey: 'menu.administrator.adminDashboard', icon: 'home', exact: true },
        ...groupAdminItems(ADMIN_RESOURCES.map((r): MenuItem => ({ id: `admin-${r.key}`, href: adminUrl(r), labelKey: r.titleKey, icon: r.path.includes('/reference/') ? 'tags' : 'library', group: r.group }))),
        { id: 'admin-feeder', href: '/administrator/feeder', labelKey: 'ad.feederPDDikti', icon: 'library', group: ['ad.feederPDDikti'] },
        { id: 'admin-chatbot', href: '/administrator/agent/chatbot', labelKey: 'ad.ragTitle', icon: 'users', group: ['ad.agent'] },
        { id: 'admin-application-preference', href: '/administrator/preference/application', labelKey: 'ad.applicationPreference', icon: 'lock', group: ['ad.preference'] },
        changePassword,
      ];
    default:
      return [
        {
          id: 'dashboard',
          href: home,
          labelKey: DASHBOARD_LABEL[roleKey] ?? 'menu.student.dashboardProfile',
          icon: 'home',
          exact: true,
        },
        changePassword,
      ];
  }
}

/** Whether `item` should be highlighted for the current path. */
export function isMenuItemActive(item: MenuItem, pathname: string): boolean {
  const path = pathname.replace(/\/+$/, '') || '/';
  const href = item.href.replace(/\/+$/, '') || '/';
  return item.exact ? path === href : path === href || path.startsWith(`${href}/`);
}
