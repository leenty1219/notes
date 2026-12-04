---
title: "AVContentKeyRequest.RetryReason"
path: /documentation/avfoundation/avcontentkeyrequest/retryreason
url: https://developer.apple.com/documentation/avfoundation/avcontentkeyrequest/retryreason
kind: struct
module: AVFoundation
platforms: "iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+"
---

# AVContentKeyRequest.RetryReason

*Structure*

The reason for asking the client to retry a content key request.

**Availability:** iOS 10.3+, iPadOS 10.3+, Mac Catalyst 13.1+, macOS 10.12.4+, tvOS 10.2+, visionOS 1.0+, watchOS 7.0+

```swift
struct RetryReason
```

## Topics

### Reasons for content key request retry

- [`receivedObsoleteContentKey`](retryreason/receivedobsoletecontentkey.md) — An obsolete key response that was set on the previous content key request.
- [`receivedResponseWithExpiredLease`](retryreason/receivedresponsewithexpiredlease.md) — A key response with an expired lease that was set on the previous content key request.
- [`timedOut`](retryreason/timedout.md) — A key response that wasn’t set soon enough.

### Initializers

- [`init(rawValue:)`](retryreason/init(rawvalue_)~856649.md) — Creates a retry reason with a string.

## Relationships

### Conforms To

- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Inspecting a request

- [`contentKey`](contentkey.md) — The generated content key.
- [`contentKeySpecifier`](contentkeyspecifier.md) — The requested content key specifier.
- [`options`](options.md) — A dictionary of options used to initialize key loading.
