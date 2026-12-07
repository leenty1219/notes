---
title: "matchesAppleEventCode(_:)"
path: /documentation/foundation/nsscriptclassdescription/matchesappleeventcode(_:)
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/matchesappleeventcode(_:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# matchesAppleEventCode(_:)

*Instance Method*

Returns a Boolean value indicating whether a primary or secondary Apple event code in the receiver matches the passed code.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func matchesAppleEventCode(_ appleEventCode: FourCharCode) -> Bool
```

## Parameters

- `appleEventCode`: An Apple event code to compare against the receiver’s primary or secondary codes.

## Return Value

[`true`](../../swift/true.md) if the receiver’s primary four-character Apple event code or any of its secondary codes (its synonyms) matches `code`; otherwise, [`false`](../../swift/false.md).

## See Also

### Getting and comparing Apple event codes

- [`appleEventCode`](appleeventcode.md) — Returns the Apple event code associated with the receiver’s class.
- [`appleEventCode(forKey:)`](appleeventcode(forkey_)~e6adef.md) — Returns the Apple event code for the specified attribute or relationship in the receiver.
