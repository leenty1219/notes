---
title: "categoryType"
path: /documentation/healthkit/hkcategorysample/categorytype
url: https://developer.apple.com/documentation/healthkit/hkcategorysample/categorytype
kind: property
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# categoryType

*Instance Property*

The category type for this sample.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
var categoryType: HKCategoryType { get }
```

## Discussion

This property contains a reference to the [`sampleType`](../hksample/sampletype.md) property that is cast as an [`HKCategoryType`](../hkcategorytype.md) object.

## See Also

### Getting Property Data

- [`value`](value.md) — The category value for this sample.
