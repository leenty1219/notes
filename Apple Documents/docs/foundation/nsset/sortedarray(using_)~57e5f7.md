---
title: "sortedArray(using:)"
path: /documentation/foundation/nsset/sortedarray(using:)
url: https://developer.apple.com/documentation/foundation/nsset/sortedarray(using:)
kind: method
module: Foundation
platforms: "iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# sortedArray(using:)

*Instance Method*

Returns an array of the set’s content sorted as specified by a given array of sort descriptors.

**Availability:** iOS 4.0+, iPadOS 4.0+, Mac Catalyst 13.1+, macOS 10.6+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func sortedArray(using sortDescriptors: [NSSortDescriptor]) -> [Any]
```

## Parameters

- `sortDescriptors`: An array of [`NSSortDescriptor`](../nssortdescriptor.md) objects.

## Return Value

An NSArray containing the set’s content sorted as specified by `sortDescriptors`.

## Discussion

The first descriptor specifies the primary key path to be used in sorting the set’s contents. Any subsequent descriptors are used to further refine sorting of objects with duplicate values. See [`NSSortDescriptor`](../nssortdescriptor.md) for additional information.
