//! Module responsible for parsing omega files, using BoxBeam's parsall library,
//! a next-gen parsing library with syntax resembling native rust.

use crate::ast;
use parsall::*;

parsers! {
    pub Program -> ast::Program { @d=Declaration.pad().rep().collect() => ast::Program(d) }

    Declaration -> ast::Declaration { @id=Id, "=".pad(), @val=HasVal
        => ast::Declaration::from(id.to_string(), val)}
    Id -> &'source str { IdStr.slice() }
    HasVal -> ast::HasValue {
        @v=Value => ast::HasValue::Value(v)
    }
    pub Value -> ast::Value {
        @v=Float => ast::Value::Float(v);
        @v=Int => ast::Value::Int(v);
        @v=Str => ast::Value::Str(v);
        @v=Char => ast::Value::Char(v);
        @v=Bool => ast::Value::Bool(v);
    }
    Type -> ast::Type {
        pmatch! {
            "nil" => ast::Type::Nil;
            "int" => ast::Type::Int;
            "str" => ast::Type::Str;
            "char" => ast::Type::Char;
            "float" => ast::Type::Float;
            "bool" => ast::Type::Bool;
            "&", @r=Type => ast::Type::Ref(Box::new(r));
            "mut".pad(), @m=Type => ast::Type::Mut(Box::new(m));
        }
    }

    Float -> f64 { (Digits, '.', Digits.opt()).slice().try_map(str::parse) }
    Int -> i64 { Digits.slice().try_map(str::parse) }
    Str -> String { '"', StrChars.delim_by_opt(EscapeSeq).join(), '"' }
    Char -> char { "'", StrChar.or(EscapeSeq), "'" }
    Bool -> bool {
        "true" => true;
        "false" => false;
    }
    pub Func -> ast::Func {
        @input=Type.delim_by(Comma).collect().wrapped("(", ")"),
        Sep, @body=Line.pad().rep().collect().wrapped("{", "}")
        => ast::Func::from(input, body, ast::Type::Nil)
    }

    pub Line -> ast::Line { @ops=Call.pad().delim_by(LnDelim).collect(), @write=Write
        => ast::Line::from(ops, write) }
    LnDelim { Digits.not(), ".", Digits.not() }
    Write -> ast::Access { "|>".pad(), Access }
    pub Call -> ast::Call {
        @cmd=Access.pad(),
        @args=HasVal.delim_by(Comma).collect().wrapped("(", ")").pad().opt()
        => ast::Call{cmd, args: args.unwrap_or(vec![])}
    }
    pub Access -> ast::Access {
        @id=Id, ':'.opt(),
        @fields=FieldValue.delim_by(":").opt().collect()
        => ast::Access{main: id.to_string(), fields}
    }
    FieldValue -> ast::Field {
        pmatch! {
            @i=Int => ast::Field::Idx(i);
            @i=Str => ast::Field::Name(i);
            @i=Id => ast::Field::Id(i.to_string());
        }
    }

    IdStr "variable ID" {
        char_filter("Unable to match IdStr",
            |c| matches!(c, 'a'..='z' | 'A'..='Z' | '_')).rep()
    }
    Comma { ",".pad() }
    Digits { ('0'..='9').rep() }
    StrChars -> &'source str {
        (['"', '\\'].not(), ..).rep_opt().slice()
    }
    StrChar -> char {
        (['"', '\\'].not(), ..)
            .slice()
            .map(|s: &str| s.chars().into_iter().collect::<Vec<char>>()[0])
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

#[cfg(test)]
mod test_parser {
    use super::*;

    #[test]
    fn test_value() {
        Value.try_match_full("42").expect("Test parsing int failed");
        Value
            .try_match_full("'c'")
            .expect("Test parsing char failed");
        Value
            .try_match_full("'\n'")
            .expect("Test parsing escaped char failed");
        Value
            .try_match_full("3.1415")
            .expect("Test parsing float failed");
        Value
            .try_match_full("\"hiii world!\"")
            .expect("Test parsing str failed");
        Value
            .try_match_full("true")
            .expect("Test parsing int failed");
    }

    #[test]
    fn test_field_access() {
        Access
            .try_match_full("access:\"first\":2:third")
            .expect("Test parsing access failed");
        Access
            .try_match_full("single_access")
            .expect("Test parsing single access failed");
    }

    #[test]
    fn test_call() {
        Call.try_match_full("test:call(1, \"second\", true)")
            .expect("Test parsing call failed");
    }

    #[test]
    fn test_line() {
        Line.try_match_full("my_list:1:second(true) . transform . cmd:subcmd |> out")
            .expect("Test parsing line failed");
    }

    #[test]
    fn test_func() {
        //let func = "(str, str, str) { read:1:\"two\" . transform |> write }";
        let func = "(str) { command . transform(1) |> write next_cmd |> write }";
        println!("Function len: {}", func.len());
        Func.try_match_full(func).expect("test parsing functions");
    }

    #[test]
    #[should_panic]
    fn test_panic() {
        let func = "(str { command.1 : transform(1) |> write next_cmd |> write }";
        println!("Function len: {}", func.len());
        Func.try_match_full(func).expect("test parsing functions");
    }
}
