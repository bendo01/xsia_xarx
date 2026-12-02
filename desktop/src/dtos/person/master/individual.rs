//! A person, from the server's `IndividualDetailResponse`. Only what a profile shows is kept.

use serde::Deserialize;

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Reference {
    #[serde(default)]
    pub name: Option<String>,
}

/// A phone number or email address
#[derive(Debug, Clone, Default, Deserialize)]
pub struct Contact {
    #[serde(default)]
    pub value: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct RecordRef {
    pub id: String,
}

#[derive(Debug, Clone, Default, Deserialize)]
pub struct Individual {
    pub id: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub front_title: Option<String>,
    #[serde(default)]
    pub last_title: Option<String>,
    /// `YYYY-MM-DD`
    #[serde(default)]
    pub birth_date: Option<String>,
    #[serde(default)]
    pub birth_place: Option<String>,
    #[serde(default)]
    pub gender: Option<Reference>,
    #[serde(default)]
    pub religion: Option<Reference>,
    #[serde(default)]
    pub phones: Vec<Contact>,
    #[serde(default)]
    pub electronic_mails: Vec<Contact>,
    /// The person's lecturer record, when they have one
    #[serde(default)]
    pub lecturer: Option<RecordRef>,
}

impl Individual {
    pub fn full_name(&self) -> String {
        full_name(&self.name, self.front_title.as_deref(), self.last_title.as_deref())
    }

    /// "place, date", or whichever of the two is known
    pub fn birth(&self) -> Option<String> {
        let parts: Vec<&str> = [self.birth_place.as_deref(), self.birth_date.as_deref()]
            .into_iter()
            .flatten()
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        (!parts.is_empty()).then(|| parts.join(", "))
    }

    pub fn gender_name(&self) -> Option<&str> {
        self.gender.as_ref().and_then(|g| g.name.as_deref())
    }

    pub fn religion_name(&self) -> Option<&str> {
        self.religion.as_ref().and_then(|r| r.name.as_deref())
    }
}

/// A name with its academic titles, as `fullName` in `web_app/src/lib/student-select.ts`: "Dr. Name, M.Kom".
pub fn full_name(name: &str, front_title: Option<&str>, last_title: Option<&str>) -> String {
    let front = front_title.map(str::trim).filter(|t| !t.is_empty());
    let last = last_title.map(str::trim).filter(|t| !t.is_empty());
    let named = match front {
        Some(front) => format!("{front} {}", name.trim()),
        None => name.trim().to_owned(),
    };
    match last {
        Some(last) => format!("{named}, {last}"),
        None => named,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_profile_fields_and_joins_the_titles() {
        let body = r#"{"id":"i1","code":"X","name":"Sample Person","front_title":"Dr.","last_title":"M.Kom","birth_date":"1980-02-03",
            "birth_place":"Kota","gender":{"id":"g","name":"Laki-laki"},"religion":null,"phones":[{"id":"p","value":"0812","type_name":null}],
            "electronic_mails":[],"lecturer":{"id":"l1","code":"0001"},"students":[]}"#;
        let person: Individual = serde_json::from_str(body).unwrap();
        assert_eq!(person.full_name(), "Dr. Sample Person, M.Kom");
        assert_eq!(person.birth().as_deref(), Some("Kota, 1980-02-03"));
        assert_eq!((person.gender_name(), person.religion_name()), (Some("Laki-laki"), None));
        assert_eq!((person.phones[0].value.as_str(), person.electronic_mails.len()), ("0812", 0));
        assert_eq!(person.lecturer.map(|l| l.id).as_deref(), Some("l1"));

        assert_eq!(full_name("Name", Some(" "), None), "Name");
        assert_eq!(full_name("Name", None, Some("S.T.")), "Name, S.T.");
        let bare: Individual = serde_json::from_str(r#"{"id":"i2","name":"Bare","birth_place":"","birth_date":null}"#).unwrap();
        assert_eq!((bare.birth(), bare.lecturer.is_none()), (None, true));
    }
}
