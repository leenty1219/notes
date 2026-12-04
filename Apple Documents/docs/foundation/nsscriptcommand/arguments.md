---
title: "arguments"
path: /documentation/foundation/nsscriptcommand/arguments
url: https://developer.apple.com/documentation/foundation/nsscriptcommand/arguments
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# arguments

*Instance Property*

Sets the arguments of the command to `args`.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var arguments: [String : Any]? { get set }
```

## Discussion

Each argument in the dictionary is identified by the same name key used for the argument in the command’s class declaration in the script suite file.

## See Also

### Accessing arguments

- [`evaluatedArguments`](evaluatedarguments.md) — Returns a dictionary containing the arguments of the command, evaluated from object specifiers to objects if necessary. The keys in the dictionary are the argument names.
