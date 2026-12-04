---
title: "URL.FormatStyle.HostDisplayOption"
path: /documentation/foundation/url/formatstyle/hostdisplayoption
url: https://developer.apple.com/documentation/foundation/url/formatstyle/hostdisplayoption
kind: struct
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# URL.FormatStyle.HostDisplayOption

*Structure*

A type that indicates whether a formatted URL should include the host component.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
struct HostDisplayOption
```

## Topics

### Display options

- [`always`](hostdisplayoption/always.md) — A display option that always displays the host component.
- [`never`](hostdisplayoption/never.md) — A display option that never displays the host component.
- [`omitIfHTTPFamily`](hostdisplayoption/omitifhttpfamily.md) — A display option that omits the host component if the URL scheme is HTTP or HTTPS.
- [`displayWhen(_:matches:)`](hostdisplayoption/displaywhen(__matches_)~127e28.md) — Returns a display option that displays the host component when a specified component matches against a set of requirement values.
- [`omitWhen(_:matches:)`](hostdisplayoption/omitwhen(__matches_)~3b80c5.md) — Returns a display option that displays the host component when a specified component matches against a set of requirement values.
- [`omitSpecificSubdomains(_:includeMultiLevelSubdomains:)`](hostdisplayoption/omitspecificsubdomains(__includemultilevelsubdomains_)~a3f405.md) — Returns a display option that omits the host component if it matches a set of subdomains.
- [`omitSpecificSubdomains(_:includeMultiLevelSubdomains:when:matches:)`](hostdisplayoption/omitspecificsubdomains(__includemultilevelsubdomains_when_matches_)~2adec0.md) — Returns a display option that omits the host component if it matches a set of subdomains and a specified component matches a set of requirements.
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
- [`URL.FormatStyle.ComponentDisplayOption`](componentdisplayoption.md) — A type that indicates whether a formatted URL should include a component.
