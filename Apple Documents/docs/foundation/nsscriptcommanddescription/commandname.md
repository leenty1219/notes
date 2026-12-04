---
title: "commandName"
path: /documentation/foundation/nsscriptcommanddescription/commandname
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/commandname
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# commandName

*Instance Property*

Returns the name of the command.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var commandName: String { get }
```

## Return Value

The command name as it appears in the application’s scriptability information; may be different from what is displayed to the scripter.

## See Also

### Getting Basic Information About the Command

- [`appleEventClassCode`](appleeventclasscode.md) — Returns the four-character code for the Apple event class of the receiver’s command.
- [`appleEventCode`](appleeventcode.md) — Returns the four-character code for the Apple event ID of the receiver’s command.
- [`commandClassName`](commandclassname.md) — Returns the name of the class that will be instantiated to handle the command.
- [`suiteName`](suitename.md) — Returns the name of the suite that contains the command described by the receiver.
