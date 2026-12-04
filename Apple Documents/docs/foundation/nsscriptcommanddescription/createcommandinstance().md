---
title: "createCommandInstance()"
path: /documentation/foundation/nsscriptcommanddescription/createcommandinstance()
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/createcommandinstance()
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# createCommandInstance()

*Instance Method*

Creates and returns an instance of the command object described by the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func createCommandInstance() -> NSScriptCommand
```

## Return Value

The command object, instantiated from [`NSScriptCommand`](../nsscriptcommand.md) or a subclass.

## See Also

### Creating Commands

- [`createCommandInstance(with:)`](createcommandinstance(with_)~1df1bd.md) — Creates and returns an instance of the command object described by the receiver in the specified memory zone.
