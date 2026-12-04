---
title: "argumentNames"
path: /documentation/foundation/nsscriptcommanddescription/argumentnames
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/argumentnames
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# argumentNames

*Instance Property*

Returns the names (or keys) for all arguments of the receiver’s command.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var argumentNames: [String] { get }
```

## Return Value

The array of argument names. If there are no arguments for the command, returns an empty array.

## See Also

### Getting Command Argument Information

- [`appleEventCodeForArgument(withName:)`](appleeventcodeforargument(withname_)~cddff3.md) — Returns the Apple event code for the specified command argument of the receiver.
- [`isOptionalArgument(withName:)`](isoptionalargument(withname_)~05c585.md) — Returns a Boolean value that indicates whether the command argument identified by the specified argument key is an optional argument.
- [`typeForArgument(withName:)`](typeforargument(withname_)~5767a1.md) — Returns the type of the command argument identified by the specified key.
