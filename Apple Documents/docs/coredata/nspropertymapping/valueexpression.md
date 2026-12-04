---
title: "valueExpression"
path: /documentation/coredata/nspropertymapping/valueexpression
url: https://developer.apple.com/documentation/coredata/nspropertymapping/valueexpression
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# valueExpression

*Instance Property*

The value expression for the property mapping.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var valueExpression: NSExpression? { get set }
```

## Discussion

The expression is used to create the value for the destination property.

## See Also

### Managing Mapping Attributes

- [`name`](name.md) — The name of the property in the destination entity for the property mapping.
- [`userInfo`](userinfo.md) — The user info for the property mapping.
