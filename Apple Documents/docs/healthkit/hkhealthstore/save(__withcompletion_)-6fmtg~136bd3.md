---
title: "save(_:withCompletion:)"
path: /documentation/healthkit/hkhealthstore/save(_:withcompletion:)-6fmtg
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/save(_:withcompletion:)-6fmtg
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# save(_:withCompletion:)

*Instance Method*

Saves the provided object to the HealthKit store.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func save(_ object: HKObject, withCompletion completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func save(_ object: HKObject) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `object`: The HealthKit object to be saved. This object can be any concrete subclass of the [`HKObject`](../hkobject.md) class (any of the [`HKCategorySample`](../hkcategorysample.md), [`HKQuantitySample`](../hkquantitysample.md), [`HKCorrelation`](../hkcorrelation.md), or [`HKWorkout`](../hkworkout.md) classes).
- `completion`: A block that this method calls as soon as the save operation is complete. This block is passed the following parameters:

  - **success**: A Boolean value. This parameter contains [`true`](../../swift/true.md) if the object was successfully saved to the HealthKit store; otherwise, [`false`](../../swift/false.md).
- **error**: An error object. If an error occurred, this object contains information about the error; otherwise, it is set to `nil`.

## Mentioned in

- [Saving data to HealthKit](../saving-data-to-healthkit.md)

## Discussion

This method operates asynchronously. As soon as the save operation is finished, it calls the completion block on a background queue.

If your app has not requested permission to share the object’s data type, the method fails with an [`HKError.Code.errorAuthorizationNotDetermined`](../hkerror/code/errorauthorizationnotdetermined.md) error. If your app has been denied permission to save the object’s data type, it fails with an [`HKError.Code.errorAuthorizationDenied`](../hkerror/code/errorauthorizationdenied.md) error. Saving an object with the same unique identifier as an object already in the HealthKit store fails with an [`HKError.Code.errorInvalidArgument`](../hkerror/code/errorinvalidargument.md) error.

In iOS 9.0 and later, saving an object to the HealthKit store sets the object’s [`sourceRevision`](../hkobject/sourcerevision.md) property to a [`HKSourceRevision`](../hksourcerevision.md) instance representing the saving app. On earlier versions of iOS, saving an object sets the [`source`](../hkobject/source.md) property to a [`HKSource`](../hksource.md) instance instead. In both cases, these values are available only after the object is retrieved from the HealthKit store. The original object is not changed.

All samples retrieved by iOS 9.0 and later are given a valid [`sourceRevision`](../hkobject/sourcerevision.md) property. If the sample was saved using an earlier version of iOS, the source revision’s version is set to `nil`.

## See Also

### Working with HealthKit objects

- [`delete(_:withCompletion:)`](delete(__withcompletion_)-78l1m~aa44b7.md) — Deletes the specified object from the HealthKit store.
- [`delete(_:withCompletion:)`](delete(__withcompletion_)-17hzm~81ec49.md) — Deletes the specified objects from the HealthKit store.
- [`deleteObjects(of:predicate:withCompletion:)`](deleteobjects(of_predicate_withcompletion_)~ccd207.md) — Deletes objects saved by this application that match the provided type and predicate.
- [`save(_:withCompletion:)`](save(__withcompletion_)-47iwb~0f548d.md) — Saves an array of objects to the HealthKit store.
