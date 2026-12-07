---
title: "URL.FormatStyle.ComponentDisplayOption"
path: /documentation/foundation/url/formatstyle/componentdisplayoption
url: https://developer.apple.com/documentation/foundation/url/formatstyle/componentdisplayoption
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# URL.FormatStyle.ComponentDisplayOption

*Structure*

A type that indicates whether a formatted URL should include a component.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct ComponentDisplayOption
```

## Topics

### Display options

- [`always`](componentdisplayoption/always.md) — A display option that always displays the component.
- [`never`](componentdisplayoption/never.md) — A display option that never displays the component.
- [`omitIfHTTPFamily`](componentdisplayoption/omitifhttpfamily.md) — A display option that omits the component if the URL scheme is any flavor of HTTP.
- [`displayWhen(_:matches:)`](componentdisplayoption/displaywhen(__matches_)~127e28.md) — Returns a display option that displays the component when a specified component meets the specified requirements.
- [`omitWhen(_:matches:)`](componentdisplayoption/omitwhen(__matches_)~3b80c5.md) — Returns a display option that omits the component when a specified component meets the specified requirements.
- [`URL.FormatStyle.Component`](component.md) — An enumeration of the components of a URL, for use in creating format style options that depend on a component’s value.

## Relationships

### Conforms To

- [`CustomStringConvertible`](../../../swift/customstringconvertible.md) — A type with a customized textual representation.
- [`Decodable`](../../../swift/decodable.md) — A type that can decode itself from an external representation.
- [`Encodable`](../../../swift/encodable.md) — A type that can encode itself to an external representation.
- [`Equatable`](../../../swift/equatable.md) — A type that can be compared for value equality.
- [`Hashable`](../../../swift/hashable.md) — A type that can be hashed into a `Hasher` to produce an integer hash value.
- [`Sendable`](../../../swift/sendable.md) — A thread-safe type whose values can be shared across arbitrary concurrent contexts without introducing a risk of data races.
- [`SendableMetatype`](../../../swift/sendablemetatype.md) — A type whose metatype can be shared across arbitrary isolation domains without introducing a risk of data races.

## See Also

### Creating a URL format style

- [`init(scheme:user:password:host:port:path:query:fragment:)`](init(scheme_user_password_host_port_path_query_fragment_)~39a5fd.md) — Creates a URL format style with the given display options.
- [`URL.FormatStyle.HostDisplayOption`](hostdisplayoption.md) — A type that indicates whether a formatted URL should include the host component.
