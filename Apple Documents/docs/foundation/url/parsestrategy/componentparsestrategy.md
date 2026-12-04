---
title: "URL.ParseStrategy.ComponentParseStrategy"
path: /documentation/foundation/url/parsestrategy/componentparsestrategy
url: https://developer.apple.com/documentation/foundation/url/parsestrategy/componentparsestrategy
kind: enum
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# URL.ParseStrategy.ComponentParseStrategy

*Enumeration*

The strategy used to parse one component of a URL.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
enum ComponentParseStrategy<Component> where Component : Decodable, Component : Encodable, Component : Hashable, Component : Sendable
```

## Overview

Use this type with the [`URL.ParseStrategy`](../parsestrategy.md) initializer and static accessors, or its modifier methods, to specify behavior for parsing components of a URL. This allows you to reject URL candidate strings that lack required components — such as a scheme, host, or path — or to fill in default values while parsing.

## Topics

### Component parse strategies

- [`URL.ParseStrategy.ComponentParseStrategy.required`](componentparsestrategy/required.md) — A strategy that requires the presence of the associated component for parsing to succeed.
- [`URL.ParseStrategy.ComponentParseStrategy.optional`](componentparsestrategy/optional.md) — A strategy that treats the presence of the associated component as optional.
- [`URL.ParseStrategy.ComponentParseStrategy.defaultValue(_:)`](componentparsestrategy/defaultvalue(__)~9b3e82.md) — A strategy that provides a default value for a component if it’s absent in the source string.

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

### Creating a URL parse strategy

- [`init(scheme:user:password:host:port:path:query:fragment:)`](init(scheme_user_password_host_port_path_query_fragment_)~39a5fd.md) — Creates a URL parse strategy with the specified component-parsing behaviors.
