---
title: "copyDescription"
path: /documentation/corefoundation/cffiledescriptorcontext/copydescription
url: https://developer.apple.com/documentation/corefoundation/cffiledescriptorcontext/copydescription
kind: property
module: Core Foundation
platforms: "iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS"
---

# copyDescription

*Instance Property*

The callback used to create a descriptive string representation of the CFFileDescriptor.

**Availability:** iOS, iPadOS, Mac Catalyst, macOS, tvOS, visionOS, watchOS

```swift
var copyDescription: ((UnsafeMutableRawPointer?) -> Unmanaged<CFString>?)!
```
