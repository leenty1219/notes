---
title: "commandClassName"
path: /documentation/foundation/nsscriptcommanddescription/commandclassname
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/commandclassname
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# commandClassName

*Instance Property*

Returns the name of the class that will be instantiated to handle the command.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var commandClassName: String { get }
```

## Return Value

The Objective-C class name (for example, `"NSGetCommand"`). This is always [`NSScriptCommand`](../nsscriptcommand.md) or a subclass.

## See Also

### Getting Basic Information About the Command

- [`appleEventClassCode`](appleeventclasscode.md) — Returns the four-character code for the Apple event class of the receiver’s command.
- [`appleEventCode`](appleeventcode.md) — Returns the four-character code for the Apple event ID of the receiver’s command.
- [`commandName`](commandname.md) — Returns the name of the command.
- [`suiteName`](suitename.md) — Returns the name of the suite that contains the command described by the receiver.
