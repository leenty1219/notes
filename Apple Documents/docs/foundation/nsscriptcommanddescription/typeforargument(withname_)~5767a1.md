---
title: "typeForArgument(withName:)"
path: /documentation/foundation/nsscriptcommanddescription/typeforargument(withname:)
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/typeforargument(withname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# typeForArgument(withName:)

*Instance Method*

Returns the type of the command argument identified by the specified key.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func typeForArgument(withName argumentName: String) -> String?
```

## Parameters

- `argumentName`: Argument name (used as a key) that identifies the command argument to examine.

## Return Value

The type of the specified command argument. Returns `nil` if there is no such argument.

## See Also

### Getting Command Argument Information

- [`appleEventCodeForArgument(withName:)`](appleeventcodeforargument(withname_)~cddff3.md) — Returns the Apple event code for the specified command argument of the receiver.
- [`argumentNames`](argumentnames.md) — Returns the names (or keys) for all arguments of the receiver’s command.
- [`isOptionalArgument(withName:)`](isoptionalargument(withname_)~05c585.md) — Returns a Boolean value that indicates whether the command argument identified by the specified argument key is an optional argument.
