---
title: "init(url:resolvingAgainstBaseURL:)"
path: /documentation/foundation/urlcomponents/init(url:resolvingagainstbaseurl:)
url: https://developer.apple.com/documentation/foundation/urlcomponents/init(url:resolvingagainstbaseurl:)
kind: init
module: Foundation
platforms: "iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# init(url:resolvingAgainstBaseURL:)

*Initializer*

Creates a URL components instance from a URL string, optionally resolving against a base URL.

**Availability:** iOS 8.0+, iPadOS 8.0+, Mac Catalyst 8.0+, macOS 10.10+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
init?(url: URL, resolvingAgainstBaseURL resolve: Bool)
```

## Parameters

- `url`: The URL string to parse.
- `resolve`: Controls whether the initializer resolves the URL against its base URL before parsing. If `url` is a relative URL, setting `resolve` to `true` creates components using the [`absoluteURL`](../url/absoluteurl.md) property.

## See Also

### Creating URL components

- [`init()`](init().md) — Creates a URL components instance without defining any of the components.
- [`init(string:)`](init(string_)~61b880.md) — Creates a URL components instance from a URL string.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
