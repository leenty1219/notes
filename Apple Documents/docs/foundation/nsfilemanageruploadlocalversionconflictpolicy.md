---
title: "NSFileManagerUploadLocalVersionConflictPolicy"
path: /documentation/foundation/nsfilemanageruploadlocalversionconflictpolicy
url: https://developer.apple.com/documentation/foundation/nsfilemanageruploadlocalversionconflictpolicy
kind: enum
module: Foundation
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+"
---

# NSFileManagerUploadLocalVersionConflictPolicy

*Enumeration*

The policies the file manager can apply to resolve conflicts when uploading a local version of a file.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+, macOS 26.0+, visionOS 26.0+

```swift
enum NSFileManagerUploadLocalVersionConflictPolicy
```

## Topics

### Working with conflict policies

- [`NSFileManagerUploadLocalVersionConflictPolicy.conflictPolicyDefault`](nsfilemanageruploadlocalversionconflictpolicy/conflictpolicydefault.md) — Resolves the conflict using the policy defined by the file provider.
- [`NSFileManagerUploadLocalVersionConflictPolicy.conflictPolicyFailOnConflict`](nsfilemanageruploadlocalversionconflictpolicy/conflictpolicyfailonconflict.md) — Resolves the conflict by causing the upload to fail.

### Working with raw values

- [`init(rawValue:)`](nsfilemanageruploadlocalversionconflictpolicy/init(rawvalue_)~856649.md)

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
- [`NSFileManagerResumeSyncBehavior`](nsfilemanagerresumesyncbehavior.md) — The behaviors the file manager can apply to resolve conflicts when resuming a sync.
- [`fetchLatestRemoteVersionOfItem(at:completionHandler:)`](filemanager/fetchlatestremoteversionofitem(at_completionhandler_)~7cf714.md) — Asynchronously fetches the latest remote version of a given item from the server.
- [`NSFileVersion`](nsfileversion.md) — A snapshot of a file at a specific point in time.
- [`uploadLocalVersionOfUbiquitousItem(at:withConflictResolutionPolicy:completionHandler:)`](filemanager/uploadlocalversionofubiquitousitem(at_withconflictresolutionpolicy_completionhandler_)~e13465.md) — Asynchronously uploads the local version of the item using the provided conflict resolution policy.
