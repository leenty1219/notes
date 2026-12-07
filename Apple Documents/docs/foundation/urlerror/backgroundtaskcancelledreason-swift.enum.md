---
title: "URLError.BackgroundTaskCancelledReason"
path: /documentation/foundation/urlerror/backgroundtaskcancelledreason-swift.enum
url: https://developer.apple.com/documentation/foundation/urlerror/backgroundtaskcancelledreason-swift.enum
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLError.BackgroundTaskCancelledReason

*Enumeration*

An enumeration of reasons used to explain the cancellation of a background task.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum BackgroundTaskCancelledReason
```

## Topics

### Cancellation reasons

- [`URLError.BackgroundTaskCancelledReason.backgroundUpdatesDisabled`](backgroundtaskcancelledreason-swift.enum/backgroundupdatesdisabled.md) — A reason that indicates the system canceled the background task because background tasks are disabled.
- [`URLError.BackgroundTaskCancelledReason.insufficientSystemResources`](backgroundtaskcancelledreason-swift.enum/insufficientsystemresources.md) — A reason that indicates the system canceled the background task because it lacks sufficient resources to perform the task.
- [`URLError.BackgroundTaskCancelledReason.userForceQuitApplication`](backgroundtaskcancelledreason-swift.enum/userforcequitapplication.md) — A reason that indicates the system canceled the background task because the user force-quit the application.

## Relationships

### Conforms To

- [`Copyable`](../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Error details

- [`failingURL`](failingurl.md) — The URL which caused a load to fail.
- [`failureURLPeerTrust`](failureurlpeertrust.md) — The state of a failed SSL handshake.
- [`failureURLString`](failureurlstring.md) — The string for the URL which caused a load to fail. *(deprecated)*
- [`downloadTaskResumeData`](downloadtaskresumedata.md) — An opaque data object used to resume a failed download task.
- [`backgroundTaskCancelledReason`](backgroundtaskcancelledreason-swift.property.md) — The reason for canceling a background task.
- [`networkUnavailableReason`](networkunavailablereason-swift.property.md) — The reason the network was unavailable for a task.
- [`URLError.NetworkUnavailableReason`](networkunavailablereason-swift.enum.md) — An enumeration of reasons explaining why a task couldn’t satisfy networking constraints.
