---
title: "defaultValue"
path: /documentation/foundation/progressmanager/property/defaultvalue
url: https://developer.apple.com/documentation/foundation/progressmanager/property/defaultvalue
kind: property
module: Foundation
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# defaultValue

*Type Property*

The default value to return when property is not set to a specific value.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, tvOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
static var defaultValue: Self.Value { get }
```

## Return Value

The default value for this property type.

## Discussion

This value is used when a progress manager doesn’t have an explicit value set for this property type.
