---
title: "appleEventCode"
path: /documentation/foundation/nsscriptclassdescription/appleeventcode
url: https://developer.apple.com/documentation/foundation/nsscriptclassdescription/appleeventcode
kind: property
module: Foundation
platforms: "Mac Catalyst 13.0+, macOS 10.0+"
---

# appleEventCode

*Instance Property*

Returns the Apple event code associated with the receiver’s class.

**Availability:** Mac Catalyst 13.0+, macOS 10.0+

```swift
var appleEventCode: FourCharCode { get }
```

## Return Value

The Apple event code associated with the receiver’s class. This is the primary code used to identify the class in Apple events.

## See Also

### Getting and comparing Apple event codes

- [`appleEventCode(forKey:)`](appleeventcode(forkey_)~e6adef.md) — Returns the Apple event code for the specified attribute or relationship in the receiver.
- [`matchesAppleEventCode(_:)`](matchesappleeventcode(__)~f4722b.md) — Returns a Boolean value indicating whether a primary or secondary Apple event code in the receiver matches the passed code.
