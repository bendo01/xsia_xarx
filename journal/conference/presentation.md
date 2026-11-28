---
title: "Compliance Anomaly Detection in Higher Education Academic Data"
theme: "tokyo-night"
color_accent: "#7aa2f7"
color_selection: "#292e42"
color_muted: "#414868"
color_background: "#1a1b26"
color_dark_background: "#13141c"
color_darker_background: "#0e0e14"
color_lighter_background: "#24283b"
color_foreground: "#a9b1d6"
color_dark_foreground: "#565f89"
color_light_foreground: "#b4bee6"
color_bright_foreground: "#c0caf5"
color_red: "#f7768e"
color_yellow: "#e0af68"
color_orange: "#eb927b"
color_green: "#9ece6a"
color_cyan: "#449dab"
color_blue: "#7aa2f7"
color_magenta: "#ad8ee6"
color_brown: "#75493d"
color_bright_red: "#ff7a93"
color_bright_yellow: "#ff9e64"
color_bright_green: "#b9f27c"
color_bright_cyan: "#0db9d7"
color_bright_blue: "#7da6ff"
color_bright_magenta: "#bb9af7"
---

# Compliance Anomaly Detection in Higher Education Academic Data

Rule-Based and Machine Learning Methods on PDDIKTI

<!-- Add author names and affiliations here (paper is double-blind). -->

---

# Why it matters

- Indonesian universities report data to **PDDIKTI** every semester
- Each institution is responsible for its accuracy
- Bad records weaken quality assurance and accreditation

<!-- Permendiktisaintek 39/2025 keeps PDDIKTI as the main data source for quality assurance. Reporting goes through the Feeder application, which applies built-in validation rules before sync. -->

---

# The problem

- Rules catch what can be written down
  - GPA > 4.0, credit load > 24
- Rules miss records that pass **every** threshold
  - but are unusual in combination
- Every new error type needs a new rule

<!-- Example of a subtle anomaly: high credit load with a very low GPA. Each value is individually valid. -->

---

# Research questions

1. Which violations do Feeder rules detect?
2. Can unsupervised detectors find records that satisfy all rules?
3. How does detection performance differ across data entities?

<!-- Contributions: rule set mapped to PDDIKTI attributes, evaluation protocol with injected anomalies, empirical comparison of rules, Isolation Forest, LOF and autoencoder. -->

---

# Data

One institution, 3 study programs, 15 semesters (2020/1 to 2026/1)

| Entity                 | Records |
| ---------------------- | ------: |
| Student-semester       |   3,948 |
| Courses                |     348 |
| Lecturer teaching      |   1,636 |

<!-- Data replicated from the Feeder web service into a relational store. 709 students, 1,607 classes, 90 lecturers. The extract already passes Feeder validation. -->

---

# Compliance rules

From the Feeder PDDIKTI guide

- GPA or semester GPA > 4.0
- Semester credits > 24
- Course credit components do not add up, or credits > 9
- Realized meetings > 18
- Overlapping study periods, duplicate students *(not evaluated)*

<!-- Overlapping study periods and duplicate students are listed in the paper but not evaluated in the experiments. Four Feeder validations are excluded: DUKCAPIL identity check (external data), gender consistency (no reference value), students without registration and missing study program settings (not record-level). -->

---

# Pipeline

```svg
<svg viewBox="0 0 800 380">
  <defs>
    <marker id="a" markerWidth="10" markerHeight="10" refX="8" refY="5" orient="auto">
      <path d="M0,0 L10,5 L0,10 z" fill="var(--accent)"/>
    </marker>
  </defs>
  <g fill="none" stroke="var(--accent)" stroke-width="2">
    <rect x="300" y="5" width="200" height="65" rx="8"/>
    <rect x="300" y="100" width="200" height="65" rx="8"/>
    <rect x="130" y="205" width="200" height="65" rx="8"/>
    <rect x="470" y="205" width="200" height="65" rx="8"/>
    <rect x="300" y="310" width="200" height="65" rx="8"/>
    <line x1="400" y1="70" x2="400" y2="96" marker-end="url(#a)"/>
    <line x1="350" y1="165" x2="250" y2="201" marker-end="url(#a)"/>
    <line x1="450" y1="165" x2="550" y2="201" marker-end="url(#a)"/>
    <line x1="250" y1="270" x2="350" y2="306" marker-end="url(#a)"/>
    <line x1="550" y1="270" x2="450" y2="306" marker-end="url(#a)"/>
  </g>
  <g font-size="18" text-anchor="middle" fill="var(--foreground)">
    <text x="400" y="33">Anomaly injection</text><text x="400" y="55" font-size="13">10 seeds</text>
    <text x="400" y="128">PDDIKTI tables</text><text x="400" y="150" font-size="13">replicated Feeder data</text>
    <text x="230" y="233">Rule-based</text><text x="230" y="255" font-size="13">detection</text>
    <text x="570" y="233">ML detectors</text><text x="570" y="255" font-size="13">IF, LOF, autoencoder</text>
    <text x="400" y="338">Evaluation</text><text x="400" y="360" font-size="13">AUC, P@k, recall</text>
  </g>
</svg>
```

<!-- Injected anomalies are added to a copy of the tables. Rules and ML detectors are applied independently, and each is scored against the injected labels. -->

---

# Three unsupervised detectors

| Detector         | Idea                      |
| ---------------- | ------------------------- |
| Isolation Forest | Random splits, path length |
| LOF              | Local density ratio       |
| Autoencoder      | Reconstruction error      |

Each detector ranks records by **its own score**

<!-- IF: 200 trees. LOF: k=20. Autoencoder: MLP with three hidden layers, up to 400 iterations. Features standardized per entity. -->

---

# Evaluation with injected anomalies

- Data already pass Feeder, so no ground truth exists
- Inject **5%** anomalies into a copy, 10 random seeds
- **Rule-based**: violate a rule on purpose
- **Subtle**: satisfy every rule, deviate in combination

<!-- Metrics: precision, recall, F1 for rules; AUC and Precision@k for ML and rules; top-k recall by anomaly type. Results are detection capability under controlled conditions, not prevalence of real violations. -->

---

# Result 1: AUC

| Entity           | Rules | IF    | LOF   | AE    |
| ---------------- | ----: | ----: | ----: | ----: |
| Student-semester | **0.906** | 0.825 | 0.887 | 0.880 |
| Course           | **1.000** | 0.986 | 0.993 | 0.890 |
| Teaching         | 0.750 | **0.981** | 0.882 | 0.864 |

<!-- Rules reach 0.906 on student-semester because the rule-based four fifths are ranked perfectly and the subtle fifth is tied: about 0.8 + 0.2 x 0.5. Courses: all injected anomalies break an arithmetic rule. -->

---

# Result 2: subtle

Top-k recall on records that satisfy every rule

| Entity           | Rules | IF    | LOF   | AE    |
| ---------------- | ----: | ----: | ----: | ----: |
| Student-semester | 0.072 | 0.018 | 0.315 | **0.341** |
| Teaching         | 0.027 | 0.690 | **0.695** | 0.105 |

Best detector depends on the entity

<!-- The rules' small non-zero values come from arbitrary tie-breaking. Isolation Forest barely sees subtle student records: each single attribute looks ordinary, so axis-parallel splits do not isolate them. -->

---

# Result 3: rule flags

| Entity           | Precision | Recall |    F1 |
| ---------------- | --------: | -----: | ----: |
| Student-semester |     1.000 |  0.813 | 0.897 |
| Course           |     1.000 |  1.000 | 1.000 |
| Teaching         |     1.000 |  0.500 | 0.667 |

Rules never false-alarm, but miss the subtle share

<!-- Rules are the only method that produces a binary flag. Precision of 1.0 is by construction, since injections come from the same rules. -->

---

# Analysis by entity

- **Student-semester**: rules lead on AUC (0.906); LOF best ML AUC (0.887), autoencoder best P@k (0.493)
- **Courses**: rules are hard to beat; ML adds little
- **Teaching**: ML matters most, IF 0.981 vs rules 0.750

<!-- Teaching: realized/planned meeting ratio is likely a strong low-dimensional signal (not tested). Autoencoder variance on courses reflects only 348 records. -->

---

# Practical implications

1. **Rules first**: exact, cheap, cite the criterion
2. **ML second**: rank what no rule describes
3. Show each detector's score, not one number
4. Score per semester, not over all history

---

# Limitations

- Anomalies are **synthetic**
- One institution, three study programs
- Default or lightly tuned hyperparameters

<!-- Teaching data: 339 of 1,636 records (20.7%) already have zero realized meetings, overlapping the injected subtle values; 29 of 410 subtle injections left the value unchanged. -->

---

# Conclusion

- Rules: exact on explicit violations, blind to subtle ones
- ML: recovers part of the subtle ones, entity-dependent
- Rules and ML are **complementary**

**Next**: real violations, more institutions, combining rule flags with detector scores, RAG links to regulation text

---

# Thank you

Questions?
