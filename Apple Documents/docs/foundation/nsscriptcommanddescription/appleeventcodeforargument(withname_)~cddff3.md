---
title: "appleEventCodeForArgument(withName:)"
path: /documentation/foundation/nsscriptcommanddescription/appleeventcodeforargument(withname:)
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/appleeventcodeforargument(withname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# appleEventCodeForArgument(withName:)

*Instance Method*

Returns the Apple event code for the specified command argument of the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func appleEventCodeForArgument(withName argumentName: String) -> FourCharCode
```

## Parameters

- `argumentName`: The argument name (used as a key) for which to obtain the corresponding Apple event code.

## Return Value

The code for the specified argument.

## See Also

### Getting Command Argument Information

- [`argumentNames`](argumentnames.md) — Returns the names (or keys) for all arguments of the receiver’s command.
- [`isOptionalArgument(withName:)`](isoptionalargument(withname_)~05c585.md) — Returns a Boolean value that indicates whether the command argument identified by the specified argument key is an optional argument.
- [`typeForArgument(withName:)`](typeforargument(withname_)~5767a1.md) — Returns the type of the command argument identified by the specified key.
