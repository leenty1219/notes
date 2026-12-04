---
title: "string(from:)"
path: /documentation/foundation/personnamecomponentsformatter/string(from:)
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/string(from:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# string(from:)

*Instance Method*

Returns a string formatted for a given `NSPersonNameComponents` object.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func string(from components: PersonNameComponents) -> String
```

## Parameters

- `components`: The name components to be formatted.

## Return Value

A formatted string representation of the given name components.

## See Also

### Converting Between Person Name Components and Strings

- [`localizedString(from:style:options:)`](localizedstring(from_style_options_)~716fa4.md) — Returns a string formatted for a given `NSPersonNameComponents` object using the provided style and options.
- [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) — Returns an attributed string formatted for a given `NSPersonNameComponents` object, with attribute annotations for each component.
- [`personNameComponents(from:)`](personnamecomponents(from_)~eefdd1.md) — Returns a person name components object from a given string.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — Returns by reference a person name components object after creating it from a given string.
