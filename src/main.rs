use std::io::{self, Write};

enum Instruction {
    Add,
    Sub,
    Mult,
    Div,
    Print,
}

impl Instruction {
    fn execute(&self, a: i32, b: Option<i32>) -> i32 {
        let second_req = match self {
            Self::Print => false,
            _ => true,
        };
        let mut sec = 0;
        if second_req {
            if let Some(num) = b {
                sec = num
            } else {
                panic!("Expectend second parameter")
            }
        }
        let result = match self {
            Self::Add => a + sec,
            Self::Div => a / sec,
            Self::Mult => a * sec,
            Self::Sub => a - sec,
            _ => a,
        };
        if let &Self::Print = self {
            println!("{}", a)
        }
        result
    }
}

enum Input {
    Value(i32),
    Operation(Instruction),
}

struct Stack {
    stack: Vec<Input>,
}

impl Stack {
    fn new() -> Self {
        return Stack { stack: Vec::new() };
    }

    fn push(&mut self, instruction: Input) {
        self.stack.push(instruction);
    }

    fn pop(&mut self) -> Option<Input> {
        self.stack.pop()
    }
}

struct Parser;

impl Parser {
    fn parse(input: &str) -> Input {
        match input {
            "+" => Input::Operation(Instruction::Add),
            "-" => Input::Operation(Instruction::Sub),
            "*" => Input::Operation(Instruction::Mult),
            "/" => Input::Operation(Instruction::Div),
            "print" => Input::Operation(Instruction::Print),
            _ => {
                let value: i32 = input.parse().expect("Invalid number");
                Input::Value(value)
            }
        }
    }

    fn parse_line(line: &str) -> Vec<Input> {
        line.split_whitespace()
            .map(|token| Self::parse(token))
            .collect()
    }
}

struct Runtime {
    stack: Stack,
}

impl Runtime {
    fn new() -> Self {
        Runtime {
            stack: Stack::new(),
        }
    }

    fn run(&mut self) {
        loop {
            print!("> ");
            io::stdout().flush().expect("Failed to flush stdout");
            let mut line_input = String::new();
            std::io::stdin()
                .read_line(&mut line_input)
                .expect("Failed to read line");
            let inputs = Parser::parse_line(&line_input);
            for input in inputs {
                match input {
                    Input::Value(val) => {
                        self.stack.push(Input::Value(val));
                    }
                    Input::Operation(Instruction::Print) => {
                        let a = match self.stack.pop() {
                            Some(Input::Value(v)) => v,
                            _ => panic!("Not enough values on stack"),
                        };
                        Instruction::Print.execute(a, None);
                    }
                    Input::Operation(op) => {
                        let b = match self.stack.pop() {
                            Some(Input::Value(v)) => Some(v),
                            _ => None,
                        };
                        let a = match self.stack.pop() {
                            Some(Input::Value(v)) => v,
                            _ => panic!("Not enough values on stack"),
                        };
                        let result = op.execute(a, b);
                        self.stack.push(Input::Value(result));
                    }
                }
            }
        }
    }

    #[allow(dead_code)]
    fn from_code(code: &str) -> Self {
        let mut runtime = Runtime::new();
        let inputs = Parser::parse_line(code);
        for input in inputs {
            match input {
                Input::Value(val) => {
                    runtime.stack.push(Input::Value(val));
                }
                Input::Operation(Instruction::Print) => {
                    let a = match runtime.stack.pop() {
                        Some(Input::Value(v)) => v,
                        _ => panic!("Not enough values on stack"),
                    };
                    Instruction::Print.execute(a, None);
                }
                Input::Operation(op) => {
                    let b = match runtime.stack.pop() {
                        Some(Input::Value(v)) => Some(v),
                        _ => None,
                    };
                    let a = match runtime.stack.pop() {
                        Some(Input::Value(v)) => v,
                        _ => panic!("Not enough values on stack"),
                    };
                    let result = op.execute(a, b);
                    runtime.stack.push(Input::Value(result));
                }
            }
        }
        runtime
    }
}

fn main() {
    Runtime::new().run();
}
