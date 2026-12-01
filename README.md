# Written answers for Homework 0
> What happened with + in debug vs release, and why do you think Rust chose that?
For me in both cases the compiler has warned me about the overflow. Rust does this to make sure that 'obvious' errors are prevented before the application reaches a runnable state.

> Why did you pick the return type you did for N vs NNN?
`N` has `15` as its max value so the we can use the smallst datatype `u8` here. For `NNN` we need at least 24 bit so since the closest datatype, which can contain 24 bits is `u32` i chose that.
