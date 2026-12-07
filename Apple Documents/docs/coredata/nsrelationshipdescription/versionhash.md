---
title: "versionHash"
path: /documentation/coredata/nsrelationshipdescription/versionhash
url: https://developer.apple.com/documentation/coredata/nsrelationshipdescription/versionhash
kind: property
module: Core Data
platforms: "iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+"
---

# versionHash

*Instance Property*

The relationship’s unique identity.

**Availability:** iOS 3.0+, iPadOS 3.0+, Mac Catalyst 13.1+, macOS 10.5+, tvOS, visionOS 1.0+, watchOS 2.0+

```swift
var versionHash: Data { get }
```

## Discussion

To calculate its version hash, the relationship combines its superclass’s [`versionHash`](../nspropertydescription/versionhash.md) property with the values of [`inverseRelationship`](inverserelationship.md), [`destinationEntity`](destinationentity.md), [`minCount`](mincount.md), and [`maxCount`](maxcount.md).
