---
title: "init(string:)"
path: /documentation/foundation/urlcomponents/init(string:)
url: https://developer.apple.com/documentation/foundation/urlcomponents/init(string:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(string:)

*Initializer*

Creates a URL components instance from a URL string.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(string: String)
```

## Parameters

- `string`: A URL location.

## Discussion

If `string` represents a malformed URL, this initializer returns `nil`.

## See Also

### Creating URL components

- [`init()`](init().md) — Creates a URL components instance without defining any of the components.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(url:resolvingAgainstBaseURL:)`](init(url_resolvingagainstbaseurl_)~621b47.md) — Creates a URL components instance from a URL string, optionally resolving against a base URL.
