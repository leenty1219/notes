---
title: "init(url:mimeType:expectedContentLength:textEncodingName:)"
path: /documentation/foundation/urlresponse/init(url:mimetype:expectedcontentlength:textencodingname:)-4s2s1
url: https://developer.apple.com/documentation/foundation/urlresponse/init(url:mimetype:expectedcontentlength:textencodingname:)-4s2s1
kind: init
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(url:mimeType:expectedContentLength:textEncodingName:)

*Initializer*

Creates an initialized [`URLResponse`](../urlresponse.md) object with the URL, MIME type, length, and text encoding set to given values.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.1+, macOS 10.2+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init(url URL: URL, mimeType MIMEType: String?, expectedContentLength length: Int, textEncodingName name: String?)
```

## Parameters

- `URL`: The URL for the new object.
- `MIMEType`: The MIME type.
- `length`: The expected content length.This value should be `–1` if the expected length is undetermined
- `name`: The text encoding name. This value may be `nil`.

## Return Value

The initialized URL response.

## Discussion

This is the designated initializer for [`URLResponse`](../urlresponse.md).

## See Also

### Related Documentation

- [`init(url:statusCode:httpVersion:headerFields:)`](../httpurlresponse/init(url_statuscode_httpversion_headerfields_)-21j4x~d52645.md) — Initializes an HTTP URL response object with a status code, protocol version, and response headers.
