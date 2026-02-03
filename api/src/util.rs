use serde::{Serialize, ser::SerializeSeq};

pub(crate) enum OneOrMany<T> {
    Single(T),
    Multiple(Vec<T>),
}

impl<T> Serialize for OneOrMany<T>
where
    T: Serialize,
{
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Single(item) => item.serialize(serializer),
            Self::Multiple(vec) => {
                let mut seq = serializer.serialize_seq(Some(vec.len()))?;

                for e in vec {
                    seq.serialize_element(e)?;
                }

                seq.end()
            }
        }
    }
}
