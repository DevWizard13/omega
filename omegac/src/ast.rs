use std::collections::HashMap;

#[derive(Debug, PartialEq)]
pub struct Program(pub Vec<Declaration>);

#[derive(Debug, PartialEq)]
pub struct Declaration {
    pub name: String,
    pub value: HasValue,
}

impl Declaration {
    pub fn from(name: String, value: HasValue) -> Self {
        Declaration { name, value }
    }
}

#[derive(Debug, PartialEq)]
pub enum HasValue {
    Value(Value),
    Access(Access),
    Line(Line),
}

#[derive(Debug, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Mut(Box<Value>),
    Ref(Box<Value>),
}

#[derive(Debug, PartialEq)]
pub struct Access {
    pub main: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, PartialEq)]
pub enum Field {
    Id(String),
    Name(String),
    Idx(i64),
}

#[derive(Debug, PartialEq)]
pub struct Line {
    read: Call,
    op: Vec<Call>,
    write: Call,
}

#[derive(Debug, PartialEq)]
pub struct Match(HashMap<String, Line>);

#[derive(Debug, PartialEq)]
pub struct Switch(Vec<(Call, Line)>);

#[derive(Debug, PartialEq)]
pub struct Call {
    pub cmd: Access,
    pub args: Vec<HasValue>,
}

#[derive(Debug, PartialEq)]
pub struct Func {
    input: Type,
    args: Vec<Declaration>,
    lines: Vec<Line>,
    out: Type,
}

#[derive(Debug, PartialEq)]
pub enum Type {
    Int,
    Float,
    Str,
    Bool,
    Mut(Box<Type>),
    Ref(Box<Type>),
}
