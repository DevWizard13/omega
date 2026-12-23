//! Library responsible for parsing omega files, using BoxBeam's parsall library,
//! a next-gen parsing library with syntax resembling native rust.

use crate::ast;
use parsall::{parsers, prelude::*};

parsers! {
    Program -> ast::Program { @d=Declaration.pad().rep().collect() => ast::Program(d) }

    Declaration -> ast::Declaration { @id=Id, "=".pad(), @val=HasVal
        => ast::Declaration::from(id.to_string(), val)}
    Id -> &'source str { IdStr.slice() }
    HasVal -> ast::HasValue {
        @v=Value => ast::HasValue::Value(v)
    }
    Value -> ast::Value {
        @i=Int => ast::Value::Int(i)
    }

    Float -> f64 { (Digits, '.', Digits.opt()).slice().try_map(str::parse) }
    Int -> i64 { Digits.slice().try_map(str::parse) }
    Str -> String { '"', StrChars.delim_by_opt(EscapeSeq).join(), '"' }
    Bool -> bool {
        "true" => true;
        "false" => false;
    }

    Access -> ast::Access { @id=Id, '.'.opt(), @fields=FieldValue.delim_by(".").collect()
        => ast::Access{main: id.to_string(), fields} }
    FieldValue -> ast::Field {
        pmatch! {
            @i=Int => ast::Field::Idx(i);
            @i=Str => ast::Field::Name(i);
            @i=Id => ast::Field::Id(i.to_string());
        }
    }

    IdStr { ('a'..='z').or('A'..='Z').or('_'..='_').rep() }
    Digits { ('0'..='9').rep() }
    StrChars -> &'source str {
        (['"', '\\'].not(), ..).rep_opt().slice()
    }
    EscapeSeq -> char {
        '\\', pmatch! {
            'r' => '\r';
            'n' => '\n';
            't' => '\t';
            @c=.. => c;
        }
    }
}
