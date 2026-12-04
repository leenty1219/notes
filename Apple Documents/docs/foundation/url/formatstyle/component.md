---
title: "URL.FormatStyle.Component"
path: /documentation/foundation/url/formatstyle/component
url: https://developer.apple.com/documentation/foundation/url/formatstyle/component
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# URL.FormatStyle.Component

*Enumeration*

An enumeration of the components of a URL, for use in creating format style options that depend on a component’s value.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum Component
```

## Overview

You use this type with style-modifying methods like [`displayWhen(_:matches:)`](componentdisplayoption/displaywhen(__matches_)~127e28.md) in [`URL.FormatStyle.ComponentDisplayOption`](componentdisplayoption.md) and [`omitWhen(_:matches:)`](hostdisplayoption/omitwhen(__matches_)~3b80c5.md) in [`URL.FormatStyle.HostDisplayOption`](hostdisplayoption.md).

## Topics

### URL format style components

- [`URL.FormatStyle.Component.scheme`](component/scheme.md) — The URL format style scheme component.
- [`URL.FormatStyle.Component.host`](component/host.md) — The URL format style host component.
- [`URL.FormatStyle.Component.port`](component/port.md) — The URL format style port component.
- [`URL.FormatStyle.Component.user`](component/user.md) — The URL format style user component.
- [`URL.FormatStyle.Component.password`](component/password.md) — The URL format style password component.
- [`URL.FormatStyle.Component.path`](component/path.md) — The URL format style path component.
- [`URL.FormatStyle.Component.query`](component/query.md) — The URL format style query component.
- [`URL.FormatStyle.Component.fragment`](component/fragment.md) — The URL format style fragment component.

## Relationships

### Conforms To

- [`Copyable`](../../../swift/copyable.md) — A type whose values can be implicitly or explicitly copied.
- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Escapable`](../../../swift/escapable.md) — A type whose values can persist beyond their immediate local scope.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`RawRepresentable`](../../../swift/rawrepresentable.md) — A type that can be converted to and from an associated raw value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Display options

- [`always`](componentdisplayoption/always.md) — A display option that always displays the component.
- [`never`](componentdisplayoption/never.md) — A display option that never displays the component.
- [`omitIfHTTPFamily`](componentdisplayoption/omitifhttpfamily.md) — A display option that omits the component if the URL scheme is any flavor of HTTP.
- [`displayWhen(_:matches:)`](componentdisplayoption/displaywhen(__matches_)~127e28.md) — Returns a display option that displays the component when a specified component meets the specified requirements.
- [`omitWhen(_:matches:)`](componentdisplayoption/omitwhen(__matches_)~3b80c5.md) — Returns a display option that omits the component when a specified component meets the specified requirements.
