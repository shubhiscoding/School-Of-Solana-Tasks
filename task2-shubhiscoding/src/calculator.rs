///-------------------------------------------------------------------------------
///
/// This is your calculator implementation task 
/// to practice enums, structs, and methods.
/// 
/// Complete the implementation of the Calculator struct and its methods.
/// 
/// The calculator should support basic arithmetic 
/// operations (addition, subtraction, multiplication)
/// with overflow protection and maintain a history 
/// of operations.
/// 
/// Tasks:
/// 1. Implement the OperationType enum methods
/// 2. Implement the Operation struct constructor
/// 3. Implement all Calculator methods
/// 
///-------------------------------------------------------------------------------

#[derive(Clone)]
pub enum OperationType {
    Addition,
    Subtraction,
    Multiplication
}

impl OperationType {
    // TODO: Return the string representation of the operation sign
    // Addition -> "+", Subtraction -> "-", Multiplication -> "*"
    pub fn get_sign(&self) -> &str {
        match self {
            OperationType::Addition => "+",
            OperationType::Multiplication => "*",
            OperationType::Subtraction => "-",
        }
    }
    
    // TODO: Perform the operation on two i64 numbers with overflow protection
    // Return Some(result) on success, None on overflow
    //
    // Example: OperationType::Multiplication.perform(x, y)
    pub fn perform(&self, x: i64, y: i64) -> Option<i64> {
        match self {
            OperationType::Addition => x.checked_add(y),
            OperationType::Multiplication => x.checked_mul(y),
            OperationType::Subtraction => x.checked_sub(y),
        }
    }
}

#[derive(Clone)]
pub struct Operation {
    pub first_num: i64,
    pub second_num: i64,
    pub operation_type: OperationType
}

impl Operation {
    // TODO: Create a new Operation with the given parameters
    pub fn new(first_num: i64, second_num: i64, operation_type: OperationType) -> Self {
        Operation { first_num, second_num, operation_type }
    }
}

pub struct Calculator {
    pub history: Vec<Operation>
}


    pub fn add(x: i64, y: i64) -> Option<i64> {
        if x == i64::MAX || y == i64::MAX {
            return None
        }
        if !(x<0|| y<0) {
            if (i64::MAX -x) < y {
                return None;
            }
        }
        if !(x<0|| y<0) {
            if (i64::MAX -y) < x {
                return None;
            }
        }
        let result = x + y;
        Some(result)
    }
    

impl Calculator {
    // TODO: Create a new Calculator with empty history
    pub fn new() -> Self {
        let history: Vec<Operation> = Vec::new();
        Calculator { history }
    }

    // TODO: Perform addition and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn addition(&mut self, x: i64, y: i64) -> Option<i64> {
        let operation = Operation {
            first_num: x,
            second_num: y,
            operation_type: OperationType::Addition
        };
        self.history.push(operation);

        if x<0 && y<0 {
            if let Some(result) = add(x.abs(), y.abs()) {
                return Some(result * -1);
            } else {
                return None;
            }
        }

        if let Some(result) = add(x, y) {
            Some(result)
        } else {
            return None;
        }
    }
    
    // TODO: Perform subtraction and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn subtraction(&mut self, x: i64, y: i64) -> Option<i64> {
        if x == i64::MIN || y == i64::MIN {
            return None
        }
        if x<0 && y <0 {
            if i64::MIN + y.abs() > x.abs() {
                return None;
            }
        }
        if y>0 && i64::MIN + y > x {
            return None;
        }
        if y<0 && x>0 {
            if (i64::MAX -x) < -y {
                return None;
            }
        }
        let result = x - y;
        let operation = Operation {
            first_num: x,
            second_num: y,
            operation_type: OperationType::Subtraction
        };
        self.history.push(operation);
        Some(result)
    }
    
    // TODO: Perform multiplication and store successful operations in history
    // Return Some(result) on success, None on overflow
    pub fn multiplication(&mut self, x: i64, y: i64) -> Option<i64> {
        if x > i64::MAX/y {
            return None
        }
        if x < i64::MIN/y {
            return None
        }
        println!("X and Y values {} {}", x, y);
        let result = x*y;
        let operation = Operation {
            first_num: x,
            second_num: y,
            operation_type: OperationType::Multiplication
        };
        self.history.push(operation);
        Some(result)
    }
    
    // TODO: Generate a formatted string showing all operations in history
    // Format: "index: first_num operation_sign second_num = result\n"
    //
    // Example: "0: 5 + 3 = 8\n1: 10 - 2 = 8\n"
    pub fn show_history(&self) -> String{
        let history_opr = &self.history;
        let mut string_ans = String::new();
        for (index, history) in history_opr.iter().enumerate() {
            let opr_sign = history.operation_type.get_sign();
            if let Some(result) = history.operation_type.perform(history.first_num, history.second_num) {
                let formatted_text = format!("{}: {} {} {} = {}\n", index, history.first_num, opr_sign, history.second_num, result);
                string_ans.push_str(&formatted_text);
            }
        }
        string_ans
    }
    
    // TODO: Repeat an operation from history by index
    // Add the repeated operation to history and return the result
    // Return None if the index is invalid
    pub fn repeat(&mut self, operation_index: usize) -> Option<i64>{
        if let Some(operation) = self.history.get(operation_index) {
            // Clone the operation since we need to use it
            let op = operation.clone();
            
            // Perform the operation using the OperationType's perform method
            let result = op.operation_type.perform(op.first_num, op.second_num)?;
            
            // Add the repeated operation to history
            self.history.push(op);
            
            Some(result)
        } else {
            None
        }
    }
    
    // TODO: Clear all operations from history
    pub fn clear_history(&mut self) {
        self.history = Vec::new();
    }
}
