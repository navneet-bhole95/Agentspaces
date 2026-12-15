; framework rust
(use_declaration argument: (_) @evidence (#match? @evidence "^axum::"))
(call_expression function: (field_expression field: (field_identifier) @route)
 arguments: (arguments . (string_literal (string_content) @path) (call_expression function: (identifier) @verb arguments: (arguments (identifier) @handler)))
 (#eq? @route "route") (#match? @verb "^(get|post|delete|put|patch)$"))
