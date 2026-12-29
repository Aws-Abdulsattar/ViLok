use super::json_string;

pub struct Example {
    pub id: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub difficulty: &'static str,
    pub description: &'static str,
    pub expected: &'static str,
    pub default_input: &'static str,
    pub code: &'static str,
}

pub struct Lesson {
    pub id: u32,
    pub title: &'static str,
    pub explanation: &'static str,
    pub exercise: &'static str,
    pub expected: &'static str,
    pub hint: &'static str,
    pub default_input: &'static str,
    pub code: &'static str,
}

pub const EXAMPLES: &[Example] = &[
    Example {
        id: "quiz",
        category: "Interactive programs",
        title: "Simple quiz",
        difficulty: "Beginner",
        description: "Asks an addition question and checks the answer (from examples/quiz.vilok).",
        expected: "With input 15, prints 'Correct!'. With any other whole number, prints 'The answer is 15.'.",
        default_input: "15",
        code: r#"show "What is 8 + 7?"
ask for a number as answer
if answer is 15
    show "Correct!"
otherwise
    show "The answer is 15."
end if"#,
    },
    Example {
        id: "hello",
        category: "Getting started",
        title: "Hello World",
        difficulty: "Beginner",
        description: "Displays a single friendly greeting on screen.",
        expected: "Prints 'Hello, world!'.",
        default_input: "",
        code: r#"show "Hello, world!""#,
    },
    Example {
        id: "greeting",
        category: "Getting started",
        title: "Personalized greeting",
        difficulty: "Beginner",
        description: "Asks for your name and welcomes you on one line.",
        expected: "With input Sam, prints 'Welcome! Sam'.",
        default_input: "Sam",
        code: r#"show "What is your name?"
ask for text as name
show "Welcome!" with name"#,
    },
    Example {
        id: "price",
        category: "Text and numbers",
        title: "Adding two prices",
        difficulty: "Beginner",
        description: "Stores a price and adds 5 to it (from examples/price.vilok).",
        expected: "Prints 25.",
        default_input: "",
        code: r#"set price to 20
set price to price + 5
show price"#,
    },
    Example {
        id: "lists",
        category: "Practical examples",
        title: "Grocery list",
        difficulty: "Beginner+",
        description: "Creates a bounded list, reads its length and items, and safely updates it.",
        expected: "Prints the starting item count, the first item, and the updated grocery list.",
        default_input: "",
        code: r#"set groceries to list of "milk", "bread", "eggs"
show "Items:" with length of groceries
show "First:" with item 1 of groceries
add "apples" to groceries
replace item 2 of groceries with "wholegrain bread"
remove item 3 from groceries
show groceries"#,
    },
    #[cfg(feature = "candidate-library")]
    Example {
        id: "pure-library",
        category: "Practical examples",
        title: "Pure standard-library workflow",
        difficulty: "Intermediate",
        description: "Find Unicode text, scale an exact quantity, convert a JSON dictionary, and import an independent typed CSV table.",
        expected: "Prints positions, measurement, canonical JSON and independent expense values.",
        default_input: "",
        code: include_str!("../../docs/design/pure-library-source.vilok"),
    },
    #[cfg(feature = "candidate-fixed-collections")]
    Example {
        id: "fixed-collections",
        category: "Practical examples",
        title: "Fixed array and matrix",
        difficulty: "Intermediate",
        description: "Create numeric and text arrays, update one position, and store a result in a rectangular matrix.",
        expected: "Prints 42, 5, blue, rose, 2, 3, 42.25 and 0 on separate lines.",
        default_input: "",
        code: include_str!("../../docs/design/fixed-collections-preview.vilok"),
    },
    #[cfg(feature = "candidate-fixed-collections")]
    Example {
        id: "matrix-arithmetic",
        category: "Practical examples",
        title: "Exact matrix arithmetic",
        difficulty: "Intermediate",
        description: "Transpose, scale, multiply and add checked matrices without changing their inputs.",
        expected: "Prints 7.5, 1, 3, 2, -2, 3.75, -6 and 1.25 on separate lines.",
        default_input: "",
        code: include_str!("../../docs/design/matrix-arithmetic.vilok"),
    },
    #[cfg(feature = "candidate-nested-collections")]
    Example {
        id: "nested-values",
        category: "Practical examples",
        title: "Immutable nested values",
        difficulty: "Intermediate",
        description: "Create homogeneous nested collections with unequal row lengths and read typed scalar leaves.",
        expected: "Prints 3, 2.5, 7 and 0 on separate lines.",
        default_input: "",
        code: include_str!("../../docs/design/nested-values-preview.vilok"),
    },
    #[cfg(feature = "candidate-tables")]
    Example {
        id: "typed-table",
        category: "Practical examples",
        title: "Typed expense ledger",
        difficulty: "Intermediate",
        description: "Declare typed columns, add and update expense rows, read a cell and delete a row.",
        expected: "Prints 250, 250.25, no, 2, Tea and 1 on separate lines.",
        default_input: "",
        code: include_str!("../../docs/design/table-source.vilok"),
    },
    #[cfg(feature = "candidate-tuples")]
    Example {
        id: "fixed-tuples",
        category: "Practical examples",
        title: "Dimensions and measurements",
        difficulty: "Intermediate",
        description: "Group different scalar values, read one position, unpack into existing names, and return a tuple from a task.",
        expected: "Prints 8, 12, 8, cm, 12.5 and kg on separate lines.",
        default_input: "",
        code: include_str!("../../docs/design/tuple-source.vilok"),
    },
    #[cfg(feature = "candidate-queues")]
    Example {
        id: "bounded-queues",
        category: "Practical examples",
        title: "FIFO and priority queues",
        difficulty: "Intermediate",
        description: "Remove requests in arrival order or highest-priority order with stable ties.",
        expected: "Prints first, second, proof, cover, draft and empty on separate lines.",
        default_input: "",
        code: include_str!("../../docs/design/queue-preview.vilok"),
    },
    #[cfg(feature = "candidate-sets")]
    Example {
        id: "ordered-set",
        category: "Practical examples",
        title: "Unique visited places",
        difficulty: "Intermediate",
        description: "Keep unique places, check membership and preserve insertion order.",
        expected: "Prints 2, found and a set with Chittagong then Dhaka.",
        default_input: "",
        code: include_str!("../../docs/design/sets-source.vilok"),
    },
    #[cfg(feature = "candidate-dictionaries")]
    Example {
        id: "dictionary",
        category: "Practical examples",
        title: "Menu price dictionary",
        difficulty: "Intermediate",
        description: "Look up a typed value by a text key, update it and take an ordered snapshot of menu names.",
        expected: "Prints 275, Coffee, Tea and 1 on separate lines.",
        default_input: "",
        code: include_str!("../../docs/design/dictionary-preview.vilok"),
    },
    #[cfg(feature = "candidate-big-decimal")]
    Example {
        id: "big-decimal",
        category: "Text and numbers",
        title: "High-precision decimal arithmetic",
        difficulty: "Intermediate",
        description: "Use a separate BigDecimal kind for explicit high-precision arithmetic and division.",
        expected: "Prints 123456789012345678901234567890.123456789012345678902 and a quotient to 40 decimal places.",
        default_input: "",
        code: include_str!("../../examples/candidates/big-decimal.vilok"),
    },
    Example {
        id: "records",
        category: "Practical examples",
        title: "Product record (draft syntax)",
        difficulty: "Beginner+",
        description: "Builds a bounded structured value, reads its fields and updates the quantity.",
        expected: "Prints the product name, stock value and updated fields in name order.",
        default_input: "",
        code: r#"set product to record
    name: "Notebook"
    quantity: 12
    unit_price: 2.50
end record
set quantity of product to 15
set inventory_value to (quantity of product) * (unit_price of product)
show name of product
show "Stock value:" with inventory_value
show product"#,
    },
    Example {
        id: "shopping",
        category: "Practical examples",
        title: "Shopping total",
        difficulty: "Beginner+",
        description: "Greets the shopper, asks how many items, adds their prices (from examples/shopping.vilok).",
        expected: "With inputs Sam, 2, 10, 15, prints 'Welcome! Sam' and 'Total in dollars: 25'.",
        default_input: "Sam\n2\n10\n15",
        code: r#"show "What is your name?"
ask for text as name
show "Welcome!" with name
show "How many items are you buying?"
ask for a number as items
set total to 0
repeat items times
    show "Enter the price in whole dollars."
    ask for a number as price
    set total to total + price
end repeat
if items is 0
    show "Your basket is empty."
otherwise
    show "Total in dollars:" with total
end if"#,
    },
    Example {
        id: "savings",
        category: "Practical examples",
        title: "Savings tracker",
        difficulty: "Beginner+",
        description: "Adds three weekly deposits to a starting balance.",
        expected: "With inputs 20, 35, 15, prints 'Total saved: 70'.",
        default_input: "20\n35\n15",
        code: r#"set saved to 0
repeat 3 times
    show "How much did you save this week?"
    ask for a number as deposit
    set saved to saved + deposit
end repeat
show "Total saved:" with saved"#,
    },
    Example {
        id: "counter",
        category: "Repetition",
        title: "Counter",
        difficulty: "Beginner",
        description: "Counts up from 1 to 5 inside a repeat block.",
        expected: "Prints 1, 2, 3, 4, and 5 on separate lines.",
        default_input: "",
        code: r#"set count to 0
repeat 5 times
    set count to count + 1
    show count
end repeat"#,
    },
    Example {
        id: "reading",
        category: "Decisions",
        title: "Reading tracker",
        difficulty: "Beginner+",
        description: "Checks whether your pages read today reach a goal of 20.",
        expected: "With input 20, prints 'Goal reached!'.",
        default_input: "20",
        code: r#"note Check the reading goal.
show "How many pages did you read today?"
ask for a number as pages
if pages is at least 20
    show "Goal reached!"
otherwise
    show "Keep reading when you can."
end if"#,
    },
    Example {
        id: "packing",
        category: "Challenges",
        title: "Packing checklist",
        difficulty: "Challenge",
        description: "Asks if you packed a charger and reminds you if you answer no.",
        expected: "With input yes, prints 'Ready to go!'. With no, prints 'Remember your charger.'.",
        default_input: "yes",
        code: r#"show "Did you pack your charger? (yes or no)"
ask for text as packed
if packed is "yes"
    show "Ready to go!"
otherwise
    show "Remember your charger."
end if"#,
    },
    Example {
        id: "unicode",
        category: "Text and numbers",
        title: "World greetings (Unicode)",
        difficulty: "Beginner",
        description: "Shows UTF-8 text in Bengali, Arabic, Japanese, accented European letters, and emoji.",
        expected: "Prints all five multilingual greeting lines cleanly.",
        default_input: "",
        code: r#"show "হ্যালো! (Bengali)"
show "مرحبا! (Arabic)"
show "こんにちは! (Japanese)"
show "Café, naïve, résumé (European)"
show "Ready to learn ViLok! 🚀""#,
    },
    Example {
        id: "discount",
        category: "Practical examples",
        title: "Order discount",
        difficulty: "Beginner+",
        description: "Uses a note, multiplication, subtraction and and-comparisons (from examples/discount.vilok).",
        expected: "With inputs 120 and 2, prints 'Subtotal: 240', 'Discount: 10', and 'Total: 230'.",
        default_input: "120\n2",
        code: r#"note Work out a small order discount.
show "What is the price?"
ask for a number as price
show "How many items?"
ask for a number as quantity
set subtotal to price * quantity
show "Subtotal:" with subtotal
if subtotal is at least 100 and quantity is more than 1
    set discount to 10
otherwise
    set discount to 0
end if
if discount is more than 0
    show "Discount:" with discount
    set total to subtotal - discount
    show "Total:" with total
otherwise
    show "No discount."
end if"#,
    },
    Example {
        id: "skip-failures",
        category: "Practical examples",
        title: "Skip a failed step",
        difficulty: "Beginner+",
        description: "Splits a bill and picks a drink, using try and otherwise when a step fails (from examples/try-basics.vilok).",
        expected: "With inputs 0 and 7, prints that one person pays 30 and that there is no drink number 7.",
        default_input: "0\n7",
        code: include_str!("../../examples/try-basics.vilok"),
    },
    Example {
        id: "text-tidy",
        category: "Practical examples",
        title: "Sort file names",
        difficulty: "Intermediate",
        description: "Sorts file names by kind with text checks, a task, a record, loops and try (from examples/text-tidy.vilok). No real files are touched.",
        expected: "With inputs cat and 3, counts 2 pictures, 2 documents and 1 other, finds 1 match, shouts CAT.PNG and splits off its ending.",
        default_input: "  cat \n3",
        code: include_str!("../../examples/text-tidy.vilok"),
    },
];

pub const LESSONS: &[Lesson] = &[
    Lesson {
        id: 1,
        title: "Your first ViLok program",
        explanation: "Every ViLok line starts with a plain English command. Click Run to see it work.",
        exercise: "Change the message inside the quotes to your own greeting, then run it.",
        expected: "Your custom message appears in the Output panel.",
        hint: "Keep straight double quotes around the text.",
        default_input: "",
        code: r#"show "Hello, ViLok!""#,
    },
    Lesson {
        id: 2,
        title: "Displaying text",
        explanation: "Each `show` command prints one line. A line starting with `note` is a note and is skipped. Blank lines help keep programs easy to read.",
        exercise: "Add a third `show` line with your favorite hobby.",
        expected: "Three lines appear in the Output panel.",
        hint: "Example: show \"Drawing\"",
        default_input: "",
        code: r#"note Two lines to start.
show "Line one"
show "Line two""#,
    },
    Lesson {
        id: 3,
        title: "Storing information",
        explanation: "`set` gives a name to a piece of text or a number so you can use it again later.",
        exercise: "Change the color to \"green\" and run again.",
        expected: "Prints green.",
        hint: "Only change the word inside the quotes.",
        default_input: "",
        code: r#"set color to "blue"
show color"#,
    },
    Lesson {
        id: 4,
        title: "Working with numbers",
        explanation: "You can add, subtract and multiply whole numbers using `+`, `-` and `*` with spaces around the sign.",
        exercise: "Change `5` to `10` so the final number becomes `30`.",
        expected: "Prints 30.",
        hint: "Edit line 2: set price to price + 10",
        default_input: "",
        code: r#"set price to 20
set price to price + 5
show price"#,
    },
    Lesson {
        id: 5,
        title: "Asking questions",
        explanation: "`ask for text as name` saves the user's reply. In this playground, put replies in Input lines. `with` joins text and values with one space.",
        exercise: "Change the Input line from Sam to your own name and run.",
        expected: "Prints 'Hello! Sam' for input Sam.",
        hint: "Look under the Output panel for Input lines.",
        default_input: "Sam",
        code: r#"show "What is your name?"
ask for text as name
show "Hello!" with name"#,
    },
    Lesson {
        id: 6,
        title: "Making decisions",
        explanation: "`if` compares two values using words like `is` or `is at least`. Always close it with `end if`.",
        exercise: "Change the Input line to 10 and run to see the `otherwise` path.",
        expected: "Prints 'The answer is 15.' for 10, and 'Correct!' for 15.",
        hint: "Try typing 10 in Input lines.",
        default_input: "15",
        code: r#"show "What is 8 + 7?"
ask for a number as answer
if answer is 15
    show "Correct!"
otherwise
    show "The answer is 15."
end if"#,
    },
    Lesson {
        id: 7,
        title: "Repeating instructions",
        explanation: "`repeat N times` runs the lines inside until `end repeat`.",
        exercise: "Change `3` to `5` so the counter finishes at 5.",
        expected: "Prints 1 through 5.",
        hint: "Edit line 2: repeat 5 times",
        default_input: "",
        code: r#"set count to 0
repeat 3 times
    set count to count + 1
    show count
end repeat"#,
    },
    Lesson {
        id: 8,
        title: "Building a small interactive program",
        explanation: "Combine `ask`, `repeat`, `set`, `with` and `if` to total items in a basket.",
        exercise: "Change Input lines to buy 3 items priced 5, 10, and 15.",
        expected: "Prints 'Total in dollars: 25' for the default inputs.",
        hint: "Input lines:\nSam\n3\n5\n10\n15",
        default_input: "Sam\n2\n10\n15",
        code: r#"show "What is your name?"
ask for text as name
show "Welcome!" with name
show "How many items?"
ask for a number as items
set total to 0
repeat items times
    show "Price in dollars?"
    ask for a number as price
    set total to total + price
end repeat
if items is 0
    show "Empty basket."
otherwise
    show "Total in dollars:" with total
end if"#,
    },
    Lesson {
        id: 9,
        title: "Understanding errors",
        explanation: "ViLok checks every line before running. Click Check on this program to inspect the error.",
        exercise: "Fix the missing `end if` so Check passes and Run prints 'Ready!'.",
        expected: "Check passed. No steps ran.",
        hint: "Add a line saying: end if",
        default_input: "",
        code: r#"set ready to 1
if ready is 1
    show "Ready!""#,
    },
    Lesson {
        id: 10,
        title: "Writing your own program",
        explanation: "You know all the commands in ViLok 0.3! Modify this starter into your own mini app.",
        exercise: "Change the question, expected answer, and messages, then download it as a .vilok file.",
        expected: "Your custom program passes Check and runs cleanly.",
        hint: "Use the Download button above the editor when finished.",
        default_input: "12",
        code: r#"show "What is 6 + 6?"
ask for a number as answer
if answer is 12
    show "Nice work!"
otherwise
    show "Try again: 6 + 6 is 12."
end if"#,
    },
];

pub const AI_INTRO: &str = "Copy this into ChatGPT, Claude, Gemini, or Copilot so it writes valid ViLok 0.3 code. Never share passwords, API keys, or private files.";

pub const AI_TIPS: &[&str] = &[
    "Curly quotes around text instead of straight double quotes.",
    "Using else, ==, >, or # comments which ViLok does not support.",
    "Mixing text and numbers inside + instead of using with.",
    "Mixing + and * without brackets, or mixing and/or in one if.",
    "Forgetting end if or end repeat. Always click Check first.",
];

pub const AI_PROMPT_TEMPLATE: &str = r#"Write a ViLok program using ONLY approved syntax. Run vilok check before executing:
- show "text", show name, show whole_number, show a + b, show "Total:" with total
- set name to value (quoted text, checked exact Number, arithmetic, or text joined with with)
- ask for text as name
- ask for a number as age
- if a is b / if a is not b / if a is more than b / if a is less than b / if a is at least b / if a is at most b ... otherwise ... end if
- if a is at least 13 and a is at most 19 (use and or or, never both in one if)
- repeat 3 times ... end repeat
- note any words on their own line

Rules:
- Lowercase commands only, one command per line.
- Straight double quotes only (no curly quotes).
- Variable names use lowercase letters with _ between words, like item_price. Avoid reserved words such as set, to, is, show, ask, with, note.
- Use +, -, *, / with spaces around the sign; ordinary Number division rounds to at most 10 decimal places. Chain the same sign left to right, or add brackets to mix signs: total + (price * 2).
- Use with to join text and numbers; it adds one space. Never use + for text.
- Ordering comparisons (more, less, at least, at most) work on numbers only.
- Set every name before using it on every path.
- Approved scalar lists use list of, one-based item N of, add, remove item, replace item; for each ... end for; typed tasks use task ... using ... as number/text, give back, end task, with private frames.
- In ordinary builds: set cells to array of 2 numbers filled with 0; replace item 1 of cells with 3. set grid to matrix of 2 rows and 3 columns filled with 0; set cell 2, 3 of grid to 4. show cell 2, 3 of grid.
- In ordinary builds: set rotated to transpose of grid; set totals to left matrix added to right matrix; set scaled to grid matrix scaled by 2; set product to left matrix multiplied by right matrix. Use a fresh result name, numeric matrices with compatible shapes, and an ordinary Number scalar.
- In ordinary builds: set data to nested numbers depth 2 from ((1, 2.5), (), (7)); show leaf at 1, 2 of data. Nested values are immutable; whole collections cannot be copied or passed.
- In ordinary builds: set amount to big decimal "1.000000000000000000001"; use +, -, * only with matching BigDecimals; set quotient to divide amount by divisor to 40 decimal places. Convert explicitly via text, never silently mix Number and BigDecimal. Explicit legacy opt-out builds must omit these forms.
- In ordinary builds: set prices to an empty dictionary of number; set key "Coffee" of prices to 250; set price to value of key "Coffee" in prices; set names to keys of prices; set count to number of keys in prices; remove key "Coffee" from prices. Use one scalar kind and exact text keys; never copy the whole dictionary.
- In ordinary builds: set expenses to table; column item as text; column amount as number; end table (each on its own line). Add row values separated by commas: add row "Coffee", 250 to expenses; show cell amount of row 1 of expenses; set cell amount of row 1 of expenses to 275; show rows of expenses; remove row 1 from expenses. Columns are fixed scalar kinds and rows start at one.
- In ordinary builds: set dimensions to tuple of 12, 8, "cm"; show position 2 of dimensions; declare width, height and unit first, then set width, height, unit from dimensions. Tasks may give back tuple of amount, "kg"; all return paths keep the same ordered scalar kinds.
- In ordinary builds: set visited to an empty set of text; add "Dhaka" to visited; remove "Dhaka" from visited; show size of visited; show visited; if "Dhaka" is in visited (with end if). Duplicates and absent removals are no-ops.
- In ordinary builds: set pending to an empty queue of text; enqueue "first" into pending; set next to dequeue from pending. Priority form: set jobs to an empty priority queue of text; enqueue "cover" into jobs with priority 3. Use a fresh scalar result name; higher exact priorities leave first, ties preserve arrival order.
- No file, network, shell or secret access; no recursion or unapproved features. If a task requires them, explain the limitation.

Task: [Describe your program here]"#;

/// True when a line is a ViLok `note` line: optional leading spaces, then
/// `note` alone or `note` followed by whitespace.
pub fn is_note_line(line: &str) -> bool {
    let rest = line.trim_start_matches(|ch: char| ch.is_whitespace());
    rest == "note"
        || rest
            .strip_prefix("note")
            .is_some_and(|after| after.starts_with(|ch: char| ch.is_whitespace()))
}

/// True when pressing Enter after this line should add one indentation step.
pub fn should_indent_after(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed == "otherwise" || trimmed == "try" {
        return true;
    }
    if let Some(rest) = trimmed.strip_prefix("if")
        && rest.starts_with(|ch: char| ch.is_whitespace())
    {
        return !rest.trim().is_empty();
    }
    if let Some(rest) = trimmed.strip_prefix("repeat")
        && rest.starts_with(|ch: char| ch.is_whitespace())
    {
        let after = rest.trim_start();
        if let Some(before) = after.strip_suffix("times") {
            return before.chars().last().is_some_and(|ch| ch.is_whitespace())
                && !before.trim().is_empty();
        }
    }
    false
}

/// JSON payload used by the browser playground UI. All lesson/example text
/// stays in Rust so the JavaScript side only renders and runs it.
pub fn playground_json() -> String {
    let mut out = String::new();
    out.push_str("{\"examples\":[");
    for (index, example) in EXAMPLES.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"id\":");
        out.push_str(&json_string(example.id));
        out.push_str(",\"category\":");
        out.push_str(&json_string(example.category));
        out.push_str(",\"title\":");
        out.push_str(&json_string(example.title));
        out.push_str(",\"difficulty\":");
        out.push_str(&json_string(example.difficulty));
        out.push_str(",\"description\":");
        out.push_str(&json_string(example.description));
        out.push_str(",\"expected\":");
        out.push_str(&json_string(example.expected));
        out.push_str(",\"defaultInput\":");
        out.push_str(&json_string(example.default_input));
        out.push_str(",\"code\":");
        out.push_str(&json_string(example.code));
        out.push('}');
    }
    out.push_str("],\"lessons\":[");
    for (index, lesson) in LESSONS.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str("{\"id\":");
        out.push_str(&lesson.id.to_string());
        out.push_str(",\"title\":");
        out.push_str(&json_string(lesson.title));
        out.push_str(",\"explanation\":");
        out.push_str(&json_string(lesson.explanation));
        out.push_str(",\"exercise\":");
        out.push_str(&json_string(lesson.exercise));
        out.push_str(",\"expected\":");
        out.push_str(&json_string(lesson.expected));
        out.push_str(",\"hint\":");
        out.push_str(&json_string(lesson.hint));
        out.push_str(",\"defaultInput\":");
        out.push_str(&json_string(lesson.default_input));
        out.push_str(",\"code\":");
        out.push_str(&json_string(lesson.code));
        out.push('}');
    }
    out.push_str("],\"aiIntro\":");
    out.push_str(&json_string(AI_INTRO));
    out.push_str(",\"aiPrompt\":");
    out.push_str(&json_string(AI_PROMPT_TEMPLATE));
    out.push_str(",\"aiTips\":[");
    for (index, tip) in AI_TIPS.iter().enumerate() {
        if index > 0 {
            out.push(',');
        }
        out.push_str(&json_string(tip));
    }
    out.push_str("]}");
    out
}
