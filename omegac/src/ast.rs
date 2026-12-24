use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq)]
pub struct Program(pub Vec<Declaration>);

#[derive(Debug, Clone, PartialEq)]
pub struct Declaration {
    pub name: String,
    pub value: HasValue,
}

impl Declaration {
    pub fn from(name: String, value: HasValue) -> Self {
        Declaration { name, value }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum HasValue {
    Value(Value),
    Access(Access),
    Line(Line),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Int(i64),
    Float(f64),
    Bool(bool),
    Str(String),
    Char(char),
    Mut(Box<Value>),
    Ref(Box<Value>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Access {
    pub main: String,
    pub fields: Vec<Field>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Field {
    Id(String),
    Name(String),
    Idx(i64),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Line {
    read: Call,
    op: Vec<Call>,
    write: Access,
}

impl Line {
    pub fn from(ops: Vec<Call>, write: Access) -> Self {
        Line {
            read: ops[0].clone(),
            op: if ops.len() > 1 {
                ops[1..ops.len()].to_vec()
            } else {
                vec![]
            },
            write,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Match(HashMap<String, Line>);

#[derive(Debug, Clone, PartialEq)]
pub struct Switch(Vec<(Call, Line)>);

#[derive(Debug, Clone, PartialEq)]
pub struct Call {
    pub cmd: Access,
    pub args: Vec<HasValue>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Func {
    input: Type,
    args: Vec<Type>,
    lines: Vec<Line>,
    out: Type,
}

impl Func {
    pub fn from(input: Vec<Type>, body: Vec<Line>, out: Type) -> Self {
        Self {
            input: input[0].clone(),
            args: if input.len() > 1 {
                input[1..input.len()].to_vec()
            } else {
                vec![]
            },
            lines: body,
            out,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Nil,
    Int,
    Float,
    Str,
    Char,
    Bool,
    Mut(Box<Type>),
    Ref(Box<Type>),
    Many(Box<Type>),
    Option(Box<Type>),
}
