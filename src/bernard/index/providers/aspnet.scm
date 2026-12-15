; framework csharp
(using_directive (qualified_name) @evidence (#eq? @evidence "Microsoft.AspNetCore.Builder"))
(invocation_expression function: (member_access_expression name: (identifier) @verb)
 arguments: (argument_list . (argument (string_literal) @path) . (argument (identifier) @handler))
 (#match? @verb "^Map(Get|Post|Delete|Put|Patch)$"))
