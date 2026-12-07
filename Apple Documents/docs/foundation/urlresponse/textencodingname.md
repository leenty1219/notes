---
title: "textEncodingName"
path: /documentation/foundation/urlresponse/textencodingname
url: https://developer.apple.com/documentation/foundation/urlresponse/textencodingname
kind: property
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# textEncodingName

*Instance Property*

The name of the text encoding provided by the response’s originating source.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
var textEncodingName: String? { get }
```

## Discussion

If no text encoding was provided by the protocol, this property’s value is `nil`.

You can convert this string to a `CFStringEncoding` value by calling [`CFStringConvertIANACharSetNameToEncoding(_:)`](../../corefoundation/cfstringconvertianacharsetnametoencoding(__)~501d0c.md). You can subsequently convert that value to an `NSStringEncoding` value by calling [`CFStringConvertEncodingToNSStringEncoding(_:)`](../../corefoundation/cfstringconvertencodingtonsstringencoding(__)~467bf8.md).

## See Also

### Getting the response properties

- [`expectedContentLength`](expectedcontentlength.md) — The expected length of the response’s content.
- [`suggestedFilename`](suggestedfilename.md) — A suggested filename for the response data.
- [`mimeType`](mimetype.md) — The MIME type of the response.
- [`url`](url.md) — The URL for the response.
