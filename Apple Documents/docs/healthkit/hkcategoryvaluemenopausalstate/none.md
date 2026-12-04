---
title: "HKCategoryValueMenopausalState.none"
path: /documentation/healthkit/hkcategoryvaluemenopausalstate/none
url: https://developer.apple.com/documentation/healthkit/hkcategoryvaluemenopausalstate/none
kind: case
module: HealthKit
platforms: "iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+"
---

# HKCategoryValueMenopausalState.none

*Case*

A value that indicates no menopausal state applies at the sample date.

**Availability:** iOS 27.0+, iPadOS 27.0+, Mac Catalyst 27.0+, macOS 27.0+, visionOS 27.0+, watchOS 27.0+

```swift
case none
```

## Mentioned in

- [Recording and querying menopausal state](../recording-and-querying-menopausal-state.md)

## Discussion

This value represents a confirmed entry that the person is neither in menopause nor perimenopause at the recorded date. It doesn’t represent unknown, unset, or missing data. Apps can use this value to record that someone explicitly confirmed the absence of a menopausal state at a particular point in time.

## See Also

### Specifying a menopausal state value

- [`HKCategoryValueMenopausalState.menopause`](menopause.md) — A value that indicates the person is in menopause at the sample date.
- [`HKCategoryValueMenopausalState.perimenopause`](perimenopause.md) — A value that indicates the person is in perimenopause at the sample date.
