---
title: "NSFileManagerResumeSyncBehavior"
path: /documentation/foundation/nsfilemanagerresumesyncbehavior
url: https://developer.apple.com/documentation/foundation/nsfilemanagerresumesyncbehavior
kind: enum
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# NSFileManagerResumeSyncBehavior

*Enumeration*

The behaviors the file manager can apply to resolve conflicts when resuming a sync.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum NSFileManagerResumeSyncBehavior
```

## Overview

You use this type when calling [`resumeSyncForUbiquitousItem(at:with:completionHandler:)`](filemanager/resumesyncforubiquitousitem(at_with_completionhandler_)~a3e989.md) to resume synchronizing. In most situations, the [`NSFileManagerResumeSyncBehavior.preserveLocalChanges`](nsfilemanagerresumesyncbehavior/preservelocalchanges.md) behavior is the best choice to avoid risk of data loss.

## Topics

### Identifying sync behaviors

- [`NSFileManagerResumeSyncBehavior.preserveLocalChanges`](nsfilemanagerresumesyncbehavior/preservelocalchanges.md) — Resumes synchronizing by uploading the local version of the file.
- [`NSFileManagerResumeSyncBehavior.afterUploadWithFailOnConflict`](nsfilemanagerresumesyncbehavior/afteruploadwithfailonconflict.md) — Resumes sync by first uploading the local version of the file, failing if the provider detects a conflict.
- [`NSFileManagerResumeSyncBehavior.dropLocalChanges`](nsfilemanagerresumesyncbehavior/droplocalchanges.md) — Resumes synchronizing by overwriting any local changes with the remote version of the file.

### Working with raw values

- [`init(rawValue:)`](nsfilemanagerresumesyncbehavior/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../swift/bitwisecopyable.md)
- [`Equatable`](../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Controlling file provider synchronization

- [`NSFileManagerSupportedSyncControls`](nsfilemanagersupportedsynccontrols.md) — An option set of the sync controls available for an item.
- [`pauseSyncForUbiquitousItem(at:completionHandler:)`](filemanager/pausesyncforubiquitousitem(at_completionhandler_)~93ae2d.md) — Asynchronously pauses sync of an item at the given URL.
- [`resumeSyncForUbiquitousItem(at:with:completionHandler:)`](filemanager/resumesyncforubiquitousitem(at_with_completionhandler_)~a3e989.md) — Asynchronously resumes the sync on a paused item using the given resume behavior.
- [`fetchLatestRemoteVersionOfItem(at:completionHandler:)`](filemanager/fetchlatestremoteversionofitem(at_completionhandler_)~7cf714.md) — Asynchronously fetches the latest remote version of a given item from the server.
- [`NSFileVersion`](nsfileversion.md) — A snapshot of a file at a specific point in time.
- [`uploadLocalVersionOfUbiquitousItem(at:withConflictResolutionPolicy:completionHandler:)`](filemanager/uploadlocalversionofubiquitousitem(at_withconflictresolutionpolicy_completionhandler_)~e13465.md) — Asynchronously uploads the local version of the item using the provided conflict resolution policy.
- [`NSFileManagerUploadLocalVersionConflictPolicy`](nsfilemanageruploadlocalversionconflictpolicy.md) — The policies the file manager can apply to resolve conflicts when uploading a local version of a file.
