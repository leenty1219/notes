---
title: "componentsWithURL:resolvingAgainstBaseURL:"
path: /documentation/foundation/nsurlcomponents/componentswithurl:resolvingagainstbaseurl:
url: https://developer.apple.com/documentation/foundation/nsurlcomponents/componentswithurl:resolvingagainstbaseurl:
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# componentsWithURL:resolvingAgainstBaseURL:

*Type Method*

Returns a URL components object by parsing the URL from an `NSURL` object.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) componentsWithURL:(NSURL *) url resolvingAgainstBaseURL:(BOOL) resolve;
```

## Parameters

- `url`: The URL to parse.
- `resolve`: Controls whether the URL should be resolved against its base URL before parsing. If [`true`](../../swift/true.md), and if the `url` parameter contains a relative URL, the original URL is resolved against its base URL before parsing by calling the [`absoluteURL`](../nsurl/absoluteurl.md) method. Otherwise, the string portion is used by itself.

## Return Value

Returns the new URL components object, or `nil` if the URL could not be parsed.

## See Also

### Creating URL components

- [`componentsWithString:`](componentswithstring_~455bd5.md) — Returns a URL components object by parsing a URL in string form.
- [`componentsWithString:encodingInvalidCharacters:`](componentswithstring_encodinginvalidcharacters_~9d38fc.md) — Returns a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init()`](init().md) — Creates a URL components object with all components left undefined.
- [`init(string:)`](init(string_)~61b880.md) — Creates a URL components object by parsing a URL in string form.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(url:resolvingAgainstBaseURL:)`](init(url_resolvingagainstbaseurl_)-3bbte~4f95cf.md) — Creates a URL components object by parsing the URL from an `NSURL` object.
