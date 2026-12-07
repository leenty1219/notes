---
title: "suiteName"
path: /documentation/foundation/nsscriptcommanddescription/suitename
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/suitename
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# suiteName

*Instance Property*

Returns the name of the suite that contains the command described by the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var suiteName: String { get }
```

## Return Value

The receiver’s suite name. Within an application’s scriptability information, named suites contain related sets of information.

## See Also

### Getting Basic Information About the Command

- [`appleEventClassCode`](appleeventclasscode.md) — Returns the four-character code for the Apple event class of the receiver’s command.
- [`appleEventCode`](appleeventcode.md) — Returns the four-character code for the Apple event ID of the receiver’s command.
- [`commandClassName`](commandclassname.md) — Returns the name of the class that will be instantiated to handle the command.
- [`commandName`](commandname.md) — Returns the name of the command.
