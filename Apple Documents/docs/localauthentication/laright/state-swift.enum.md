---
title: "LARight.State"
path: /documentation/localauthentication/laright/state-swift.enum
url: https://developer.apple.com/documentation/localauthentication/laright/state-swift.enum
kind: enum
module: Local Authentication
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+"
---

# LARight.State

*Enumeration*

The possible states for a right during authorization.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, visionOS 1.0+

```swift
enum State
```

## Overview

You can use key-value observation and the [`Combine`](../../combine.md) framework to observe the authorization state of an [`LARight`](../laright.md) instance:

```swift
let right = LARight()
let cancellable = right
    .publisher(for: \.state)
    .sink { _ in
        print("Right updated to \(right.state)")
    }

try await right.authorize(localizedReason: "Access sandcastle competition designs")
```

## Topics

### Authorization states

- [`LARight.State.authorizing`](state-swift.enum/authorizing.md) — The authorization is in progress but not completed.
- [`LARight.State.authorized`](state-swift.enum/authorized.md) — The authorization completed successfully.
- [`LARight.State.notAuthorized`](state-swift.enum/notauthorized.md) — The authorization failed.
- [`LARight.State.unknown`](state-swift.enum/unknown.md) — The authorization is in an unknown state.

### Initializers

- [`init(rawValue:)`](state-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Authentication and access

- [`LARight`](../laright.md) — A grouped set of requirements that gate access to a resource or operation.
- [`LAContext`](../lacontext.md) — A mechanism for evaluating authentication policies and access controls.
