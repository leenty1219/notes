---
title: "EnumURLRepresentation"
path: /documentation/appintents/enumurlrepresentation
url: https://developer.apple.com/documentation/appintents/enumurlrepresentation
kind: struct
module: App Intents
platforms: "iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+"
---

# EnumURLRepresentation

*Structure*

The type that provides the URL for an app enum.

**Availability:** iOS 18.0+, iPadOS 18.0+, Mac Catalyst 18.0+, macOS 15.0+, tvOS 18.0+, visionOS 2.0+, watchOS 11.0+

```swift
struct EnumURLRepresentation<Enum> where Enum : AppEnum
```

## Overview

If you adopt the [`URLRepresentableEnum`](urlrepresentableenum.md) protocol in an app enum, use this type to build the URL for your type. Construct the type as a Swift string that contains characters suitable for use in a URL. To adjust the URL dynamically for your content, include a reference to your app enum value as part of the content. The following example shows an app enum type that includes the enum’s current value in the final URL:

```swift
enum Destination: String, AppEnum, URLRepresentableEnum {
   case root
   case locationServices

   static var urlRepresentation = URLRepresentation("https://example.com/root=\(.rawValue)")
}
```

If you need to differentiate URLs by more than the enum’s current value, provide an array of values for your representation instead. The following example shows the same enum from the previous example, but with distinct strings for each case.

```swift
enum Destination: String, AppEnum, URLRepresentableEnum {
   case root
   case locationServices

   static var urlRepresentation = URLRepresentation([
      .root: "https://example.com/link1=\(.root)",
      .locationServices: "https://example.com/link2=\(.locationServices)"
   ])
}
```

Make sure you define your app enum type using a URL-friendly value. The system automatically converts values of type [`String`](../swift/string.md), [`Int`](../swift/int.md), and [`URL`](../foundation/url.md) to values suitable for inclusion in a URL.

## Topics

### Structures

- [`EnumURLRepresentation.EnumSingleURLRepresentation`](enumurlrepresentation/enumsingleurlrepresentation.md)

### Initializers

- [`init(_:)`](enumurlrepresentation/init(__)-1odm~1df8e1.md) — Creates a URL representation for an app enum using the provided dictionary.
- [`init(_:)`](enumurlrepresentation/init(__)-6p999~2aa740.md) — Creates a URL representation for an app enum using the provided Swift string.

## Relationships

### Conforms To

- [`ExpressibleByExtendedGraphemeClusterLiteral`](../swift/expressiblebyextendedgraphemeclusterliteral.md) — A type that can be initialized with a string literal containing a single extended grapheme cluster.
- [`ExpressibleByStringInterpolation`](../swift/expressiblebystringinterpolation.md) — A type that can be initialized by string interpolation with a string literal that includes expressions.
- [`ExpressibleByStringLiteral`](../swift/expressiblebystringliteral.md) — A type that can be initialized with a string literal.
- [`ExpressibleByUnicodeScalarLiteral`](../swift/expressiblebyunicodescalarliteral.md) — A type that can be initialized with a string literal containing a single Unicode scalar value.

## See Also

### Universal link navigation

- [`URLRepresentableEnum`](urlrepresentableenum.md) — An interface you apply to an app enum type so the system can handle it like a universal link.
- [`CustomURLRepresentationParameterConvertible`](customurlrepresentationparameterconvertible.md) — An interface that allows a type to express its contents in a URL representation.
