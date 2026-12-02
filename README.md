# Written answers for Homework 0
> What happened with + in debug vs release, and why do you think Rust chose that?

In the debug build, I get a panic with the message `attempt to add with overflow`. With `--release` my application ran and printed out `44` (result of `200 + 100 % 256`). Rust ommits the overflow checks in `--release` because of preformance reasons.

> What happened with + in debug vs release, and why do you think Rust chose that?


> Why did you pick the return type you did for N vs NNN?

`N` has `15` as its max value so the we can use the smallst datatype `u8` here. For `NNN` we need at least 12 bit so since the closest datatype, which can contain 12 bits is `u16` I chose that.


## Regarding Clippy warnings
The clippy warning 'warning: fields `cmd`, `x`, `y`, `n`, and `nnn` are never read' are ignored by me due to the later planned use of these variables.
