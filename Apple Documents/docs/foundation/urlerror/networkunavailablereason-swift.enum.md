---
title: "URLError.NetworkUnavailableReason"
path: /documentation/foundation/urlerror/networkunavailablereason-swift.enum
url: https://developer.apple.com/documentation/foundation/urlerror/networkunavailablereason-swift.enum
kind: enum
module: Foundation
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# URLError.NetworkUnavailableReason

*Enumeration*

An enumeration of reasons explaining why a task couldn’t satisfy networking constraints.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
enum NetworkUnavailableReason
```

## Overview

The network may be unavailable due to restrictions placed on the [`URLSessionConfiguration`](../urlsessionconfiguration.md), such as [`allowsConstrainedNetworkAccess`](../urlsessionconfiguration/allowsconstrainednetworkaccess.md), [`allowsExpensiveNetworkAccess`](../urlsessionconfiguration/allowsexpensivenetworkaccess.md) and [`allowsCellularAccess`](../urlsessionconfiguration/allowscellularaccess.md).

## Topics

### Unavailability reasons

- [`URLError.NetworkUnavailableReason.cellular`](networkunavailablereason-swift.enum/cellular.md) — A reason that indicates network is unavailable because the interface is cellular and cellular network is disabled.
- [`URLError.NetworkUnavailableReason.constrained`](networkunavailablereason-swift.enum/constrained.md) — A reason that indicates network is unavailable because the user enabled “Low Data Mode” in the Settings app.
- [`URLError.NetworkUnavailableReason.expensive`](networkunavailablereason-swift.enum/expensive.md) — A reason that indicates network is unavailable because the system marked the interface as expensive.

### Enumeration Cases

- [`URLError.NetworkUnavailableReason.ultraConstrained`](networkunavailablereason-swift.enum/ultraconstrained.md)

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
- [`URLError.BackgroundTaskCancelledReason`](backgroundtaskcancelledreason-swift.enum.md) — An enumeration of reasons used to explain the cancellation of a background task.
- [`networkUnavailableReason`](networkunavailablereason-swift.property.md) — The reason the network was unavailable for a task.
