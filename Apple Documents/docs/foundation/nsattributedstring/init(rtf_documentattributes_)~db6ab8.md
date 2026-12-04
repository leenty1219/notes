---
title: "init(RTF:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/init(rtf:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(rtf:documentattributes:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(RTF:documentAttributes:)

*Initializer*

Creates an attributed string by decoding the stream of RTF commands and data in the specified data object.

**Availability:** macOS 10.0+

```swift
init?(RTF data: Data, documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

```swift
init?(rtf data: Data, documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

## Parameters

- `data`: The data containing RTF content.
- `dict`: An in-out dictionary containing document-level attributes. On output, this method updates the dictionary to contain any document-specific keys found in the data. Specify `nil` if you don’t want the document attributes.

## Return Value

Returns an initialized attributed string object, or `nil` if the method can’t decode the data.

## Discussion

Also returns by reference in `dict` a dictionary containing document-level attributes described in [`NSAttributedString.DocumentAttributeKey`](documentattributekey.md). `dict` may be `NULL`, in which case no document attributes are returned. Returns an initialized object, or `nil` if `data` can’t be decoded.

## See Also

### Creating from RTF

- [`init(RTFD:documentAttributes:)`](init(rtfd_documentattributes_)~423c1b.md) — Creates an attributed string by decoding the stream of RTFD commands and data in the specified data object.
- [`init(RTFDFileWrapper:documentAttributes:)`](init(rtfdfilewrapper_documentattributes_)~23507a.md) — Creates an attributed string from the specified file wrapper that contains an RTFD document.
