---
title: "init(RTFD:documentAttributes:)"
path: /documentation/foundation/nsattributedstring/init(rtfd:documentattributes:)
url: https://developer.apple.com/documentation/foundation/nsattributedstring/init(rtfd:documentattributes:)
kind: init
module: Foundation
platforms: "macOS 10.0+"
---

# init(RTFD:documentAttributes:)

*Initializer*

Creates an attributed string by decoding the stream of RTFD commands and data in the specified data object.

**Availability:** macOS 10.0+

```swift
init?(RTFD data: Data, documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

```swift
init?(rtfd data: Data, documentAttributes dict: AutoreleasingUnsafeMutablePointer<NSDictionary?>?)
```
*Platforms: macOS*

## Parameters

- `data`: The data containing the RTFD content.
- `dict`: An in-out dictionary containing document-level attributes. On output, this method updates the dictionary to contain any document-specific keys found in the data. Specify `nil` if you don’t want the document attributes.

## Return Value

Returns an initialized attributed string object, or `nil` if the method can’t decode the data.

## See Also

### Creating from RTF

- [`init(RTF:documentAttributes:)`](init(rtf_documentattributes_)~db6ab8.md) — Creates an attributed string by decoding the stream of RTF commands and data in the specified data object.
- [`init(RTFDFileWrapper:documentAttributes:)`](init(rtfdfilewrapper_documentattributes_)~23507a.md) — Creates an attributed string from the specified file wrapper that contains an RTFD document.
