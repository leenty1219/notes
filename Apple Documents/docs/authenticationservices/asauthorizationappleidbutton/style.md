---
title: "ASAuthorizationAppleIDButton.Style"
path: /documentation/authenticationservices/asauthorizationappleidbutton/style
url: https://developer.apple.com/documentation/authenticationservices/asauthorizationappleidbutton/style
kind: enum
module: Authentication Services
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+"
---

# ASAuthorizationAppleIDButton.Style

*Enumeration*

A style for the authorization button.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.1+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+

```swift
enum Style
```

## Topics

### Choosing a Button Style

- [`ASAuthorizationAppleIDButton.Style.black`](style/black.md) — A black button.
- [`ASAuthorizationAppleIDButton.Style.white`](style/white.md) — A white button.
- [`ASAuthorizationAppleIDButton.Style.whiteOutline`](style/whiteoutline.md) — A button with a white outline.

### Initializers

- [`init(rawValue:)`](style/init(rawvalue_)~856649.md)

## Relationships

### Conforms To

- [`BitwiseCopyable`](../../swift/bitwisecopyable.md)
- [`Equatable`](../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Styling the Button

- [`cornerRadius`](cornerradius.md) — The radius, in points, for the rounded corners on the Apple ID sign-in button.
- [`ASAuthorizationAppleIDButton.ButtonType`](buttontype.md) — A type for the authorization button.
