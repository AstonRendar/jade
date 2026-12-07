use crate::domain::port::DataFormat;
use crate::domain::value_object::Data;

pub fn properties_of(format: &impl DataFormat, yaml: Option<&str>) -> Option<Vec<(String, Data)>> {
    match yaml.map(|yaml| format.parse(yaml)) {
        None | Some(Ok(Data::Null)) => Some(Vec::new()),
        Some(Ok(Data::Map(properties))) => Some(properties),
        Some(_) => None,
    }
}

pub fn merge_properties(
    mut existing: Vec<(String, Data)>,
    added: Vec<(String, Data)>,
) -> Vec<(String, Data)> {
    for (key, value) in added {
        match existing.iter_mut().find(|(name, _)| *name == key) {
            None => existing.push((key, value)),
            Some((_, Data::List(items))) => {
                if let Data::List(new) = value {
                    for item in new {
                        if !items.contains(&item) {
                            items.push(item);
                        }
                    }
                }
            }
            Some(_) => {}
        }
    }
    existing
}
