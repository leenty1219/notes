---
title: "appleEventCode(forKey:)"
path: /documentation/foundation/nsscriptclassdescription/appleeventcode(forkey:)
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/appleeventcode(forkey:)
kind: method
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# appleEventCode(forKey:)

*Instance Method*

Returns the Apple event code for the specified attribute or relationship in the receiver.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
func appleEventCode(forKey key: String) -> FourCharCode
```

## Parameters

- `key`: The identifying key for an attribute or relationship of the receiver.

## Return Value

The four-character Apple event code associated with the attribute or relationship identified by `key` in the receiver or, if none exists, in the class description for the receiver’s superclass. Returns `0` if no such attribute or relationship is found.

## See Also

### Getting and comparing Apple event codes

- [`appleEventCode`](appleeventcode.md) — Returns the Apple event code associated with the receiver’s class.
- [`matchesAppleEventCode(_:)`](matchesappleeventcode(__)~f4722b.md) — Returns a Boolean value indicating whether a primary or secondary Apple event code in the receiver matches the passed code.
