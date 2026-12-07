---
title: "string(from:countStyle:)"
path: /documentation/foundation/bytecountformatter/string(from:countstyle:)
url: https://developer.apple.com/documentation/foundation/bytecountformatter/string(from:countstyle:)
kind: method
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# string(from:countStyle:)

*Type Method*

Formats the value of the given measurement using the given `countStyle`.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
class func string(from measurement: Measurement<UnitInformationStorage>, countStyle: ByteCountFormatter.CountStyle) -> String
```

## Discussion

Throws an exception if the given measurement’s unit does not belong to the `NSUnitInformationStorage` dimension.
