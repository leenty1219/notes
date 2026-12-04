---
title: "createCommandInstance(with:)"
path: /documentation/foundation/nsscriptcommanddescription/createcommandinstance(with:)
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/createcommandinstance(with:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# createCommandInstance(with:)

*Instance Method*

Creates and returns an instance of the command object described by the receiver in the specified memory zone.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func createCommandInstance(with zone: NSZone? = nil) -> NSScriptCommand
```

## Parameters

- `zone`: The memory zone from which to allocate the command.

## Return Value

The command object, instantiated from [`NSScriptCommand`](../nsscriptcommand.md) or a subclass.

## See Also

### Creating Commands

- [`createCommandInstance()`](createcommandinstance().md) — Creates and returns an instance of the command object described by the receiver.
