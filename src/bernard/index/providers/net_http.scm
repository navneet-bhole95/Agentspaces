; framework go
(import_spec path: (interpreted_string_literal) @evidence (#eq? @evidence "\"net/http\""))
(call_expression function: (selector_expression operand: (identifier) @pkg field: (field_identifier) @fn)
 arguments: (argument_list . (interpreted_string_literal) @path (identifier) @handler .)
 (#eq? @pkg "http") (#eq? @fn "HandleFunc"))
