---
title: "appleEventCodeForReturnType"
path: /documentation/foundation/nsscriptcommanddescription/appleeventcodeforreturntype
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/appleeventcodeforreturntype
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# appleEventCodeForReturnType

*Instance Property*

Returns the Apple event code that identifies the command’s return type.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var appleEventCodeForReturnType: FourCharCode { get }
```

## Return Value

The event code for the command’s return type.

## See Also

### Related Documentation

- [`appleEventCodeForArgument(withName:)`](appleeventcodeforargument(withname_)~cddff3.md) — Returns the Apple event code for the specified command argument of the receiver.

### Getting Command Return-Type Information

- [`returnType`](returntype.md) — Returns the return type of the command.
