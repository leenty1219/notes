---
title: "CFAttributedStringGetTypeID()"
path: /documentation/corefoundation/cfattributedstringgettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfattributedstringgettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFAttributedStringGetTypeID()

*Function*

Returns the type identifier for the CFAttributedString opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFAttributedStringGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFAttributedString opaque type.

## Discussion

CFMutableAttributedString objects have the same type identifier as CFAttributedString objects.
