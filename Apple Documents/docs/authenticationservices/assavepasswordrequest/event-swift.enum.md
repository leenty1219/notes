---
title: "ASSavePasswordRequest.Event"
path: /documentation/authenticationservices/assavepasswordrequest/event-swift.enum
url: https://developer.apple.com/documentation/authenticationservices/assavepasswordrequest/event-swift.enum
kind: enum
module: Authentication Services
platforms: "iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+"
---

# ASSavePasswordRequest.Event

*Enumeration*

**Availability:** iOS 26.2+, iPadOS 26.2+, Mac Catalyst 26.2+, visionOS 26.2+

```swift
enum Event
```

## Topics

### Enumeration Cases

- [`ASSavePasswordRequest.Event.formDidDisappear`](event-swift.enum/formdiddisappear.md) — The save event that occurs when a form is submitted or removed from the screen without prompting the user.
- [`ASSavePasswordRequest.Event.generatedPasswordFilled`](event-swift.enum/generatedpasswordfilled.md) — A save event that occurs when generated password is filled into a not yet submitted form.
- [`ASSavePasswordRequest.Event.userInitiated`](event-swift.enum/userinitiated.md) — The save event that occurs when a user has expressly stated they wish to save the credential.

### Initializers

- [`init(rawValue:)`](event-swift.enum/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.
