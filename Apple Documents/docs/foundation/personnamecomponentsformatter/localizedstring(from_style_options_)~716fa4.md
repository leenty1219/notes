---
title: "localizedString(from:style:options:)"
path: /documentation/foundation/personnamecomponentsformatter/localizedstring(from:style:options:)
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/localizedstring(from:style:options:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# localizedString(from:style:options:)

*Type Method*

Returns a string formatted for a given `NSPersonNameComponents` object using the provided style and options.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
class func localizedString(from components: PersonNameComponents, style nameFormatStyle: PersonNameComponentsFormatter.Style, options nameOptions: PersonNameComponentsFormatter.Options = []) -> String
```

## Parameters

- `components`: The name components to be formatted.
- `nameFormatStyle`: A format style for the name components. For possible values, see [`PersonNameComponentsFormatter.Style`](style-swift.enum.md).
- `nameOptions`: The formatting options for the name components. For possible values, see [`PersonNameComponentsFormatter.Options`](options.md).

## Return Value

A formatted string representation of the given name components.

## Discussion

This method is a convenience for formatting name components without creating an instance of `NSPersonNameComponentsFormatter`. For greater customizability, you can create an instance of `NSPersonNameComponentsFormatter` and use [`string(from:)`](string(from_)~d8553b.md) instead.

## See Also

### Converting Between Person Name Components and Strings

- [`string(from:)`](string(from_)~d8553b.md) — Returns a string formatted for a given `NSPersonNameComponents` object.
- [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) — Returns an attributed string formatted for a given `NSPersonNameComponents` object, with attribute annotations for each component.
- [`personNameComponents(from:)`](personnamecomponents(from_)~eefdd1.md) — Returns a person name components object from a given string.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — Returns by reference a person name components object after creating it from a given string.
