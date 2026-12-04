---
title: "getObjectValue(_:for:errorDescription:)"
path: /documentation/foundation/personnamecomponentsformatter/getobjectvalue(_:for:errordescription:)
url: https://developer.apple.com/documentation/foundation/personnamecomponentsformatter/getobjectvalue(_:for:errordescription:)
kind: method
module: Foundation
platforms: "iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# getObjectValue(_:for:errorDescription:)

*Instance Method*

Returns by reference a person name components object after creating it from a given string.

**Availability:** iOS 9.0+, iPadOS 9.0+, Mac Catalyst 13.1+, macOS 10.11+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func getObjectValue(_ obj: AutoreleasingUnsafeMutablePointer<AnyObject?>?, for string: String, errorDescription error: AutoreleasingUnsafeMutablePointer<NSString?>?) -> Bool
```

## Parameters

- `obj`: On return, contains an instance of [`NSPersonNameComponents`](../nspersonnamecomponents.md), or `nil` if conversion failed.
- `string`: A string that is parsed to create a person name components object.
- `error`: If an error occurs, upon return contains an [`NSError`](../nserror.md) object in the [`NSCocoaErrorDomain`](../nscocoaerrordomain.md) with code [`NSFormattingError`](../nsformattingerror-swift.var.md) that explains why the conversion failed. If you pass in `nil` for error, you are indicating that you are not interested in error information.

## Return Value

[`true`](../../swift/true.md) if conversion succeeded; otherwise [`false`](../../swift/false.md).

## See Also

### Converting Between Person Name Components and Strings

- [`localizedString(from:style:options:)`](localizedstring(from_style_options_)~716fa4.md) — Returns a string formatted for a given `NSPersonNameComponents` object using the provided style and options.
- [`string(from:)`](string(from_)~d8553b.md) — Returns a string formatted for a given `NSPersonNameComponents` object.
- [`annotatedString(from:)`](annotatedstring(from_)~3de8a4.md) — Returns an attributed string formatted for a given `NSPersonNameComponents` object, with attribute annotations for each component.
- [`personNameComponents(from:)`](personnamecomponents(from_)~eefdd1.md) — Returns a person name components object from a given string.
