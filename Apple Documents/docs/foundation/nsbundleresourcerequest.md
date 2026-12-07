---
title: "NSBundleResourceRequest"
path: /documentation/foundation/nsbundleresourcerequest
url: https://developer.apple.com/documentation/foundation/nsbundleresourcerequest
kind: class
module: Foundation
platforms: "iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)"
---

# NSBundleResourceRequest

*Class*

A resource manager you use to download content hosted on the App Store at the time your app needs it.

**Availability:** iOS 9.0+ (deprecated 27.0), iPadOS 9.0+ (deprecated 27.0), Mac Catalyst 13.1+ (deprecated 27.0), tvOS 9.0+ (deprecated 27.0), visionOS 1.0+ (deprecated 27.0), watchOS 2.0+ (deprecated 27.0)

```swift
class NSBundleResourceRequest
```

## Overview

You identify on-demand resources during development by creating string identifiers known as tags and assigning one or more tags to each resource. An [`NSBundleResourceRequest`](nsbundleresourcerequest.md) object manages the resources marked by one or more tags.

You use the resource request to inform the system when the managed tags are needed and when you have finished accessing them. The resource request manages the downloading of any resources marked with the managed tags that are not already on the device and informs your app when the resources are ready for use.

> **Note**
>
>  This class ignores calls from Mac apps built with Mac Catalyst.

The system will not attempt to purge the resources marked with a tag from on-device storage as long as at least one [`NSBundleResourceRequest`](nsbundleresourcerequest.md) object is managing the tag. Apps can access resources after the completion handler of either [`beginAccessingResources(completionHandler:)`](nsbundleresourcerequest/beginaccessingresources(completionhandler_)~d704a9.md) or [`conditionallyBeginAccessingResources(completionHandler:)`](nsbundleresourcerequest/conditionallybeginaccessingresources(completionhandler_)~b75801.md) is called successfully. Management ends after a call to [`endAccessingResources()`](nsbundleresourcerequest/endaccessingresources().md) or after the resource request object is deallocated.

Other properties and methods let you track the progress of a download, change the priority of a download, and check whether the resources marked by a set of tags are already on the device. Methods in [`Bundle`](bundle.md) indicate to the system the relative importance of preserving a tag in memory after it is no longer in use. For more information, see [`setPreservationPriority(_:forTags:)`](bundle/setpreservationpriority(__fortags_)~6f888f.md) and [`preservationPriority(forTag:)`](bundle/preservationpriority(fortag_)~724192.md).

> **Important**
>
>  An [`NSBundleResourceRequest`](nsbundleresourcerequest.md) object can only be used for one successful resource request.

## Topics

### Initializing a resource request

- [`init(tags:)`](nsbundleresourcerequest/init(tags_)~fefbb6.md) — Initializes a resource request for managing the on-demand resources marked with any of the set of specified tags. The managed resources are loaded into the main bundle. *(deprecated)*
- [`init(tags:bundle:)`](nsbundleresourcerequest/init(tags_bundle_)~012fb5.md) — Initializes a resource request for managing the on-demand resources marked with any of the set of specified tags. The managed resources are loaded into the specified bundle. *(deprecated)*

### Accessing the configuration

- [`bundle`](nsbundleresourcerequest/bundle.md) — A reference to the bundle used for storing the downloaded resources. (read-only) *(deprecated)*
- [`tags`](nsbundleresourcerequest/tags.md) — A set of strings, with each string specifying a tag used to mark on-demand resources managed by the request. (read-only) *(deprecated)*

### Requesting resources

- [`beginAccessingResources(completionHandler:)`](nsbundleresourcerequest/beginaccessingresources(completionhandler_)~d704a9.md) — Requests access to the resources marked with the managed tags. If any of the resources are not on the device, they are requested from the App Store. *(deprecated)*
- [`conditionallyBeginAccessingResources(completionHandler:)`](nsbundleresourcerequest/conditionallybeginaccessingresources(completionhandler_)~b75801.md) — Checks whether the resources marked with the tags managed by the request are already on the device. If all of the resources are on the device, you can begin accessing those resources. *(deprecated)*
- [`endAccessingResources()`](nsbundleresourcerequest/endaccessingresources().md) — Informs the system that you have finished accessing the resources marked with the tags managed by the request. *(deprecated)*

### Setting the download priority

- [`loadingPriority`](nsbundleresourcerequest/loadingpriority.md) — A hint to the system of the relative priority of the resource request. *(deprecated)*
- [`NSBundleResourceRequestLoadingPriorityUrgent`](nsbundleresourcerequestloadingpriorityurgent.md) *(deprecated)*

### Tracking progress

- [`progress`](nsbundleresourcerequest/progress.md) — A reference to the progress object associated with the specified resource request. (read-only) *(deprecated)*

### Errors

- [`NSBundleErrorMaximum`](nsbundleerrormaximum-swift.var.md) — The end of the range of error codes reserved for bundle errors.
- [`NSBundleErrorMinimum`](nsbundleerrorminimum-swift.var.md) — The start of the range of error codes reserved for bundle errors.
- [`NSBundleOnDemandResourceExceededMaximumSizeError`](nsbundleondemandresourceexceededmaximumsizeerror-swift.var.md) — The application exceeded the amount of on-demand resources content in use at one time.
- [`NSBundleOnDemandResourceInvalidTagError`](nsbundleondemandresourceinvalidtagerror-swift.var.md) — The application specified a tag that the system couldn’t find in the application tag manifest.
- [`NSBundleOnDemandResourceOutOfSpaceError`](nsbundleondemandresourceoutofspaceerror-swift.var.md) — Insufficient space available to download the requested on-demand resources.

### Working with notifications

- [`NSBundleResourceRequestLowDiskSpace`](nsnotification/name-swift.struct/nsbundleresourcerequestlowdiskspace.md) — Posted after the system detects that the amount of available disk space is getting low. The notification is posted to the default notification center. *(deprecated)*

### Working with notification messages

- [`NSBundleResourceRequest.LowDiskSpaceMessage`](nsbundleresourcerequest/lowdiskspacemessage.md) — A message the system sends when it detects the amount of available disk space getting low. *(deprecated)*

## Relationships

### Inherits From

- [`NSObject`](../objectivec/nsobject-swift.class.md) — The root class of most Objective-C class hierarchies, from which subclasses inherit a basic interface to the runtime system and the ability to behave as Objective-C objects.

### Conforms To

- [`CVarArg`](../swift/cvararg.md) — A type whose instances can be encoded, and appropriately passed, as elements of a C `va_list`.
- [`CustomDebugStringConvertible`](../swift/customdebugstringconvertible.md) — A type with a customized textual representation suitable for debugging purposes.
- [`CustomStringConvertible`](../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`NSObjectProtocol`](../objectivec/nsobjectprotocol.md) — The group of methods that are fundamental to all Objective-C objects.
- [`ProgressReporting`](progressreporting.md) — An interface for objects that report progress using a single progress instance.
