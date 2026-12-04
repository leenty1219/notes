---
title: "CFDataGetTypeID()"
path: /documentation/corefoundation/cfdatagettypeid()
url: https://developer.apple.com/documentation/corefoundation/cfdatagettypeid()
kind: func
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# CFDataGetTypeID()

*Function*

Returns the type identifier for the CFData opaque type.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
func CFDataGetTypeID() -> CFTypeID
```

## Return Value

The type identifier for the CFData opaque type.

## Discussion

CFMutableData objects have the same type identifier as CFData objects.
