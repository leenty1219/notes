---
title: "supportsCommand(_:)"
path: /documentation/foundation/nsscriptclassdescription/supportscommand(_:)
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/supportscommand(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# supportsCommand(_:)

*Instance Method*

Returns a Boolean value indicating whether the receiver or any superclass supports the specified command.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func supportsCommand(_ commandDescription: NSScriptCommandDescription) -> Bool
```

## Parameters

- `commandDescription`: A description for a script command, such as `duplicate`, `make`, or `move`. Encapsulates the scriptability information for that command, such as its Objective-C selector, its argument names and types, and its return type (if any).

## Return Value

[`true`](../../swift/true.md) if an the receiver or the instance of `NSScriptClassDescription` of any superclass of the receiver’s class lists the command described by `commandDesc` among its supported commands; otherwise, [`false`](../../swift/false.md).

## See Also

### Getting command information

- [`selector(forCommand:)`](selector(forcommand_)~b38d18.md) — Returns the selector associated with the receiver for the specified command description.
