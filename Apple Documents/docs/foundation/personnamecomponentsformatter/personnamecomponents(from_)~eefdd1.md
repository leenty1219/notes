---
title: "personNameComponents(from:)"
path: /documentation/foundation/personnamecomponentsformatter/personnamecomponents(from:)
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/personnamecomponents(from:)
kind: method
module: Foundation
platforms: "iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+"
---

# personNameComponents(from:)

*Instance Method*

Returns a person name components object from a given string.

**Availability:** iOS 10.0+, iPadOS 10.0+, Mac Catalyst 13.1+, macOS 10.12+, tvOS 10.0+, visionOS 1.0+, watchOS 3.0+

```swift
func personNameComponents(from string: String) -> PersonNameComponents?
```

## Parameters

- `string`: A string that is parsed to create a person name components object.

## Return Value

An [`NSPersonNameComponents`](../nspersonnamecomponents.md) object parsing string using the receiver’s format, or `nil` if no components could be parsed.

## Discussion

This method uses a combination of locale rules and heuristics to determine the most likely name components for a particular string representation. Parsing name components from a representation created for an existing name components object may not produce equivalent results.

> **Important**
>
>  Currently, only names using Latin or CJK scripts are supported.

Here are some general rules that describe the name component parsing behavior:

- Names in Latin script have components delimited by whitespace.
- Names with a single delimited component are parsed into their most likely name component.
- Names in Latin script with more than two delimited components may include middle components in the `givenName`, `middleName`, or `familyName` name components.
- Names in Latin script that are inverted may be parsed into components in a different order than they appear; names in CJK script that are inverted will not typically produce the correct results.
- Names in Latin script may use a comma to indicate name inversion.
- Names in Latin script have capitalization preserved between string representation and parsed components.
- Text between parentheses or brackets, as well as extraneous characters in names is ignored.

| String | `namePrefix` | `givenName` | `middleName` | `familyName` | `nameSuffix` |
|---|---|---|---|---|---|
| Jonathan Appleseed |  | Jonathan |  | Appleseed |  |
| Jonathan Paul Appleseed |  | Jonathan | Paul | Appleseed |  |
| John Paul Appleseed |  | John Paul |  | Appleseed |  |
| Jonathan P. Appleseed |  | Jonathan | P. | Appleseed |  |
| Dr. Jonathan, Esq. | Dr. | Jonathan |  |  | Esq. |
| jonathan appleseed |  | jonathan |  | appleseed |  |
| Appleseed, Jonathan |  | Jonathan |  | Appleseed |  |
| Appleseed Jonathan |  | Jonathan |  | Appleseed |  |
| APPLESEED Jonathan |  | Jonathan |  | APPLESEED |  |
| Jonathan (a.k.a. Johnny) Appleseed 🍎 |  | Jonathan |  | Appleseed |  |
| 杨振宁 |  | 振宁 |  | 杨 |  |
| Jean-Philippe de Zélicourt |  | Jean-Philippe |  | de Zélicourt |  |
| Max Mustermann |  | Max |  | Mustermann |  |
| 木田泰夫 |  | 泰夫 |  | 木田 |  |
| José Ramiro Martín González de Rivera |  | José | Ramiro | Martín González de Rivera |  |

## See Also

### Converting Between Person Name Components and Strings

- [`localizedString(from:style:options:)`](localizedstring(from_style_options_)~716fa4.md) — Returns a string formatted for a given `NSPersonNameComponents` object using the provided style and options.
- [`string(from:)`](string(from_)~d8553b.md) — Returns a string formatted for a given `NSPersonNameComponents` object.
- [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) — Returns an attributed string formatted for a given `NSPersonNameComponents` object, with attribute annotations for each component.
- [`getObjectValue(_:for:errorDescription:)`](getobjectvalue(__for_errordescription_)~e58dd2.md) — Returns by reference a person name components object after creating it from a given string.
