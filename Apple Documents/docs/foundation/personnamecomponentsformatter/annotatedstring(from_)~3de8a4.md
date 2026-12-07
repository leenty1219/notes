---
title: "annotatedString(from:)"
path: /documentation/foundation/personnamecomponentsformatter/annotatedstring(from:)
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/annotatedstring(from:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# annotatedString(from:)

*Instance Method*

Returns an attributed string formatted for a given `NSPersonNameComponents` object, with attribute annotations for each component.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func annotatedString(from components: PersonNameComponents) -> NSAttributedString
```

## Parameters

- `components`: A formatted string representation of the given name components.

## Return Value

An attributed string representation of the given name components. You can determine the person component corresponding to a particular range of the attributed string by querying the `NSPersonNameComponentKey` attribute, providing one of the `NSPersonNameComponent` constant values defined below as the attribute value.

## Discussion

Use this method to style individual components of a formatted name, such as a name in a label.

## See Also

### Converting Between Person Name Components and Strings

- [`localizedString(from:style:options:)`](localizedstring(from_style_options_)~716fa4.md) — Returns a string formatted for a given `NSPersonNameComponents` object using the provided style and options.
- [`string(from:)`](string(from_)~d8553b.md) — Returns a string formatted for a given `NSPersonNameComponents` object.
- [`personNameComponents(from:)`](personnamecomponents(from_)~eefdd1.md) — Returns a person name components object from a given string.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — Returns by reference a person name components object after creating it from a given string.
