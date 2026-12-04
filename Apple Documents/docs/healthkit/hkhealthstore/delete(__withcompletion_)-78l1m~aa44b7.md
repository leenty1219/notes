---
title: "delete(_:withCompletion:)"
path: /documentation/healthkit/hkhealthstore/delete(_:withcompletion:)-78l1m
url: https://developer.apple.com/documentation/healthkit/hkhealthstore/delete(_:withcompletion:)-78l1m
kind: method
module: HealthKit
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+"
---

# delete(_:withCompletion:)

*Instance Method*

Deletes the specified object from the HealthKit store.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 13.0+, macOS 13.0+, visionOS 1.0+, watchOS 2.0+

```swift
func delete(_ object: HKObject, withCompletion completion: @escaping @Sendable (Bool, (any Error)?) -> Void)
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

```swift
func delete(_ object: HKObject) async throws
```
*Platforms: iOS, iPadOS, Mac Catalyst, macOS, visionOS, watchOS*

## Parameters

- `object`: An object that this app has previously saved to the HealthKit store.
- `completion`: A block that this method calls as soon as the delete operation is complete. This block is passed the following parameters:

  - **success**: A Boolean value. This parameter contains [`true`](../../swift/true.md) if the object was successfully deleted; otherwise, [`false`](../../swift/false.md).
- **error**: An error object. If an error occurred, this object contains information about the error; otherwise, it is set to `nil`.

## Discussion

Your app can delete only those objects that it has previously saved to the HealthKit store. If the user revokes sharing permission, you can no longer delete the object. This method operates asynchronously. As soon as the delete operation is finished, it calls the completion block on a background queue.

If your app has not requested permission to share the object’s data type, the method fails with an [`HKError.Code.errorAuthorizationNotDetermined`](../hkerror/code/errorauthorizationnotdetermined.md) error. If your app has been denied permission to share the object’s data type, it fails with an [`HKError.Code.errorAuthorizationDenied`](../hkerror/code/errorauthorizationdenied.md) error.

HealthKit stores a temporary [`HKDeletedObject`](../hkdeletedobject.md) entry, letting you query for recently deleted objects. However, the deleted objects are periodically removed to save storage space. If you want your app to receive notifications about all the deleted objects, set up an observer query, and enable it for background delivery. In the background query’s update handler, create an [`HKAnchoredObjectQuery`](../hkanchoredobjectquery.md) object to gather the list of recently deleted objects.

> **Note**
>
>  Although your app can manage only the objects it created and saved, users can always delete any data through the Health app.

## See Also

### Working with HealthKit objects

- [`delete(_:withCompletion:)`](delete(__withcompletion_)-17hzm~81ec49.md) — Deletes the specified objects from the HealthKit store.
- [`deleteObjects(of:predicate:withCompletion:)`](deleteobjects(of_predicate_withcompletion_)~ccd207.md) — Deletes objects saved by this application that match the provided type and predicate.
- [`save(_:withCompletion:)`](save(__withcompletion_)-6fmtg~136bd3.md) — Saves the provided object to the HealthKit store.
- [`save(_:withCompletion:)`](save(__withcompletion_)-47iwb~0f548d.md) — Saves an array of objects to the HealthKit store.
