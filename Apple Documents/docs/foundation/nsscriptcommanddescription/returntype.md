---
title: "returnType"
path: /documentation/foundation/nsscriptcommanddescription/returntype
url: https://developer.apple.com/documentation/foundation/nsscriptcommanddescription/returntype
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# returnType

*Instance Property*

Returns the return type of the command.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var returnType: String? { get }
```

## Return Value

The receiver’s command return type; for example, `"NSNumber"` or `"NSDictionary"`).

## See Also

### Getting Command Return-Type Information

- [`appleEventCodeForReturnType`](appleeventcodeforreturntype.md) — Returns the Apple event code that identifies the command’s return type.
