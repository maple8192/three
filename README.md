# Three

## 構文

```
prog  <- stmt* EOF
stmt  <- (Ident "=" / "print")? expr ";"
expr  <- term (("+" / "-") term)*
term  <- unary (("*" / "/" / "%") unary)*
unary <- ("+" / "-")? prim
prim  <- Num / Ident / "(" expr ")"
```
