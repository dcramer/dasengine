//! One change to a running world, made by a tool. It can be recorded, repeated and undone.

use das_entity::{Entity, Kind, Reader, Value, World};

#[derive(Clone, Debug, PartialEq)]
pub enum Change {
    /// `path` is a component and a field, such as `Walker.yaw`.
    Set {
        entity: Entity,
        path: String,
        value: Value,
    },
    Add {
        entity: Entity,
        component: String,
    },
    Remove {
        entity: Entity,
        component: String,
    },
    /// Its components, and its long lists.
    New {
        parts: Vec<(String, Vec<u8>)>,
        lists: Vec<(String, Vec<u8>)>,
    },
    End {
        entity: Entity,
    },
}

/// A component as it was, by name, so that it can come back.
fn parts_of(world: &World, entity: Entity) -> Vec<(String, Vec<u8>)> {
    let known = world.components_of(entity);
    known
        .iter()
        .filter_map(|(id, info)| Some((info.name.to_owned(), world.bytes(entity, *id)?.0.to_vec())))
        .collect()
}

fn write_part(world: &mut World, entity: Entity, name: &str, bytes: &[u8]) -> Result<(), String> {
    world.add_by_name(entity, name)?;
    let id = world.registry().find(name).ok_or_else(|| format!("there is no component {name}"))?;
    world.write_bytes(entity, id, bytes)
}

impl Change {
    /// Makes the change. Returns the entity it was about, and what would undo it.
    pub fn make(&self, world: &mut World) -> Result<(Entity, Vec<Self>), String> {
        match self {
            Self::Set { entity, path, value } => {
                let old = world.read(*entity, path)?;
                world.write(*entity, path, *value)?;
                Ok((*entity, vec![Self::Set { entity: *entity, path: path.clone(), value: old }]))
            }
            Self::Add { entity, component } => {
                if parts_of(world, *entity).iter().any(|(name, _)| name == component) {
                    return Err(format!("{entity} already has {component}"));
                }
                world.add_by_name(*entity, component)?;
                Ok((*entity, vec![Self::Remove { entity: *entity, component: component.clone() }]))
            }
            Self::Remove { entity, component } => {
                let id = world.registry().find(component);
                let old = id.and_then(|id| world.bytes(*entity, id)).map(|(bytes, _)| bytes.to_vec());
                world.remove_by_name(*entity, component)?;
                let old = old.ok_or_else(|| format!("{entity} has no {component}"))?;
                let mut undo = vec![Self::Add { entity: *entity, component: component.clone() }];
                let info = world.registry().info(id.expect("found above"));
                undo.extend(info.fields.iter().map(|field| Self::Set {
                    entity: *entity,
                    path: format!("{component}.{}", field.name),
                    value: Value::read(field.kind, &old[field.offset..][..field.kind.size()]),
                }));
                Ok((*entity, undo))
            }
            Self::New { parts, lists } => {
                let entity = world.spawn(());
                let mut fill = || {
                    parts.iter().try_for_each(|(name, bytes)| write_part(world, entity, name, bytes))?;
                    lists.iter().try_for_each(|(name, bytes)| world.write_list(entity, name, bytes))
                };
                if let Err(problem) = fill() {
                    world.despawn(entity);
                    return Err(problem);
                }
                Ok((entity, vec![Self::End { entity }]))
            }
            Self::End { entity } => {
                let parts = parts_of(world, *entity);
                let owned = |(name, bytes): (&str, &[u8])| (name.to_owned(), bytes.to_vec());
                let lists = world.lists_as_bytes(*entity).map(owned).collect();
                if !world.despawn(*entity) {
                    return Err(format!("{entity} does not exist"));
                }
                Ok((*entity, vec![Self::New { parts, lists }]))
            }
        }
    }

    pub(crate) fn put(&self, out: &mut Vec<u8>) {
        let text = |out: &mut Vec<u8>, text: &str| {
            out.extend((text.len() as u16).to_le_bytes());
            out.extend(text.bytes());
        };
        let id = |out: &mut Vec<u8>, entity: &Entity| out.extend(entity.to_bits().to_le_bytes());
        match self {
            Self::Set { entity, path, value } => {
                let kind = kind_of(*value);
                let mut bytes = vec![0; kind.size()];
                value.write(kind, &mut bytes).expect("a value fits its own kind");
                out.push(0);
                id(out, entity);
                text(out, path);
                out.push(kind as u8);
                out.extend(bytes);
            }
            Self::Add { entity, component } => {
                out.push(1);
                id(out, entity);
                text(out, component);
            }
            Self::Remove { entity, component } => {
                out.push(2);
                id(out, entity);
                text(out, component);
            }
            Self::New { parts, lists } => {
                out.push(3);
                for all in [parts, lists] {
                    out.push(all.len() as u8);
                    for (name, bytes) in all {
                        text(out, name);
                        out.extend((bytes.len() as u32).to_le_bytes());
                        out.extend(bytes);
                    }
                }
            }
            Self::End { entity } => {
                out.push(4);
                id(out, entity);
            }
        }
    }

    pub(crate) fn read(reader: &mut Reader) -> Result<Self, String> {
        let kind = reader.u8()?;
        if kind == 3 {
            let mut read = || -> Result<Vec<_>, String> {
                let mut all = Vec::new();
                for _ in 0..reader.u8()? {
                    let name = reader.text()?.to_owned();
                    let size = reader.count(1)?;
                    all.push((name, reader.take(size)?.to_vec()));
                }
                Ok(all)
            };
            return Ok(Self::New { parts: read()?, lists: read()? });
        }
        let entity = Entity::from_bits(reader.u64()?);
        Ok(match kind {
            0 => {
                let path = reader.text()?.to_owned();
                let kind = *Kind::ALL.get(usize::from(reader.u8()?)).ok_or("a change has an unknown kind")?;
                Self::Set { entity, path, value: Value::read(kind, reader.take(kind.size())?) }
            }
            1 => Self::Add { entity, component: reader.text()?.to_owned() },
            2 => Self::Remove { entity, component: reader.text()?.to_owned() },
            4 => Self::End { entity },
            other => return Err(format!("there is no change of kind {other}")),
        })
    }
}

/// The widest kind that holds this value exactly.
fn kind_of(value: Value) -> Kind {
    match value {
        Value::Number(_) => Kind::F64,
        Value::Whole(_) => Kind::U64,
        Value::Bool(_) => Kind::Bool,
        Value::Vec3(_) => Kind::Vec3,
        Value::DVec3(_) => Kind::DVec3,
        Value::Quat(_) => Kind::Quat,
        Value::Entity(_) => Kind::Entity,
    }
}
