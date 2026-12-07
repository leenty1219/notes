---
title: "HKAppleWalkingSteadinessClassificationForQuantity"
path: /documentation/healthkit/hkapplewalkingsteadinessclassificationforquantity
url: https://developer.apple.com/documentation/healthkit/hkapplewalkingsteadinessclassificationforquantity
kind: func
module: HealthKit
platforms: "iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+"
---

# HKAppleWalkingSteadinessClassificationForQuantity

*Function*

Provides a classification for a score that measures the steadiness of the user’s gait.

**Availability:** iOS 15.0+, iPadOS 15.0+, Mac Catalyst 15.0+, macOS 13.0+, visionOS 1.0+, watchOS 8.0+

```occ
extern BOOL HKAppleWalkingSteadinessClassificationForQuantity(HKQuantity *value, HKAppleWalkingSteadinessClassification *classificationOut, NSError **errorOut);
```

## Parameters

- `value`: An [`HKQuantity`](hkquantity.md) instance that contains a percentage value between `0.0` and `1.0`. Use the [`HKUnit`](hkunit.md) class’s [`percent()`](hkunit/percent().md) method to define the units for these values.
- `classificationOut`: A [`HKAppleWalkingSteadinessClassificationForQuantity`](hkapplewalkingsteadinessclassificationforquantity.md) reference, which the method sets if the classification is successful.
- `errorOut`: A [`NSError`](../foundation/nserror.md) reference, which the method sets if it can’t convert the `value` parameter into a classification. You can pass `nil` if you don’t want to receive error information.

## Return Value

Returns [`true`](../swift/true.md) if the method successfully classified the value. If an error occurred, it returns [`false`](../swift/false.md).

## Discussion

Use this method to get the Walking Steadiness classification for an [`appleWalkingSteadiness`](hkquantitytypeidentifier/applewalkingsteadiness.md) sample.

## See Also

### Walking steadiness classifications

- [`HKAppleWalkingSteadinessClassification`](hkapplewalkingsteadinessclassification.md) — A classification of a score based on the steadiness of the user’s gait.
- [`HKAppleWalkingSteadinessMaximumQuantityForClassification`](hkapplewalkingsteadinessmaximumquantityforclassification.md) — Returns the maximum score for the steadiness of the user’s gait based on the provided classification.
- [`HKAppleWalkingSteadinessMinimumQuantityForClassification`](hkapplewalkingsteadinessminimumquantityforclassification.md) — Returns the minimum score for the steadiness of the user’s gait based on the provided classification.
