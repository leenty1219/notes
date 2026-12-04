---
title: "NSFileManagerSupportedSyncControls"
path: /documentation/foundation/nsfilemanagersupportedsynccontrols
url: https://developer.apple.com/documentation/foundation/nsfilemanagersupportedsynccontrols
kind: struct
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+"
---

# NSFileManagerSupportedSyncControls

*Structure*

An option set of the sync controls available for an item.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, tvOS 26.0+, visionOS 26.0+, watchOS 26.0+

```swift
struct NSFileManagerSupportedSyncControls
```

## Overview

Get an instance of this type by calling [`resourceValues(forKeys:)`](url/resourcevalues(forkeys_)~816584.md) on a [`URL`](url.md) instance (Swift) or [`getResourceValue(_:forKey:)`](nsurl/getresourcevalue(__forkey_)~a91fc1.md) on an [`NSURL`](nsurl.md) (Swift or Objective-C) and passing in the key [`ubiquitousItemSupportedSyncControlsKey`](urlresourcekey/ubiquitousitemsupportedsynccontrolskey.md).

## Topics

### Inspecting supported sync controls

- [`pauseSync`](nsfilemanagersupportedsynccontrols/pausesync.md) — The file provider supports pausing the sync on the item.
- [`failUploadOnConflict`](nsfilemanagersupportedsynccontrols/failuploadonconflict.md) — The file provider supports failing an upload if the local and server versions conflict.

### Working with raw values

- [`init(rawValue:)`](nsfilemanagersupportedsynccontrols/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`ExpressibleByArrayLiteral`](../swift/expressiblebyarrayliteral.md) — A type that can be initialized using an array literal.
- [`OptionSet`](../swift/optionset.md) — A type that presents a mathematical set interface to a bit set.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
- [`SetAlgebra`](../swift/setalgebra.md) — A type that provides mathematical set operations.

## See Also

### Controlling file provider synchronization

- [`pauseSyncForUbiquitousItem(at:completionHandler:)`](filemanager/pausesyncforubiquitousitem(at_completionhandler_)~93ae2d.md) — Asynchronously pauses sync of an item at the given URL.
- [`resumeSyncForUbiquitousItem(at:with:completionHandler:)`](filemanager/resumesyncforubiquitousitem(at_with_completionhandler_)~a3e989.md) — Asynchronously resumes the sync on a paused item using the given resume behavior.
- [`NSFileManagerResumeSyncBehavior`](nsfilemanagerresumesyncbehavior.md) — The behaviors the file manager can apply to resolve conflicts when resuming a sync.
- [`fetchLatestRemoteVersionOfItem(at:completionHandler:)`](filemanager/fetchlatestremoteversionofitem(at_completionhandler_)~7cf714.md) — Asynchronously fetches the latest remote version of a given item from the server.
- [`NSFileVersion`](nsfileversion.md) — A snapshot of a file at a specific point in time.
- [`uploadLocalVersionOfUbiquitousItem(at:withConflictResolutionPolicy:completionHandler:)`](filemanager/uploadlocalversionofubiquitousitem(at_withconflictresolutionpolicy_completionhandler_)~e13465.md) — Asynchronously uploads the local version of the item using the provided conflict resolution policy.
- [`NSFileManagerUploadLocalVersionConflictPolicy`](nsfilemanageruploadlocalversionconflictpolicy.md) — The policies the file manager can apply to resolve conflicts when uploading a local version of a file.
