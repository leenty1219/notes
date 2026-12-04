---
title: "isOptionalArgument(withName:)"
path: /documentation/foundation/nsscriptcommanddescription/isoptionalargument(withname:)
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/isoptionalargument(withname:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# isOptionalArgument(withName:)

*Instance Method*

Returns a Boolean value that indicates whether the command argument identified by the specified argument key is an optional argument.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func isOptionalArgument(withName argumentName: String) -> Bool
```

## Parameters

- `argumentName`: Argument name (used as a key) that identifies the command argument to examine.

## Return Value

[`true`](../../swift/true.md) if the specified argument exists and is optional; otherwise, [`false`](../../swift/false.md).

## See Also

### Getting Command Argument Information

- [`appleEventCodeForArgument(withName:)`](appleeventcodeforargument(withname_)~cddff3.md) — Returns the Apple event code for the specified command argument of the receiver.
- [`argumentNames`](argumentnames.md) — Returns the names (or keys) for all arguments of the receiver’s command.
- [`typeForArgument(withName:)`](typeforargument(withname_)~5767a1.md) — Returns the type of the command argument identified by the specified key.
