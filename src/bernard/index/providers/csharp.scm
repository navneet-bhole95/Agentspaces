; c_sharp::LANGUAGE cs
(method_declaration name: (_) @def) @scope
[(class_declaration name: (_) @type) (interface_declaration name: (_) @type) (struct_declaration name: (_) @type)]
(invocation_expression function: [(identifier) (member_access_expression name: (_) @method)] @call)
(using_directive (_) @import)
