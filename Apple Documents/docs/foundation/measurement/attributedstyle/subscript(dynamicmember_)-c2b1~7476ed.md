---
title: "subscript(dynamicMember:)"
path: /documentation/foundation/measurement/attributedstyle/subscript(dynamicmember:)-c2b1
url: https://developer.apple.com/documentation/foundation/measurement/attributedstyle/subscript(dynamicmember:)-c2b1
kind: subscript
module: Foundation
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+"
---

# subscript(dynamicMember:)

*Instance Subscript*

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 1.0+, watchOS 11.0+

```swift
subscript<T>(dynamicMember key: WritableKeyPath<Measurement<UnitType>.FormatStyle, T>) -> T { get set }
```
