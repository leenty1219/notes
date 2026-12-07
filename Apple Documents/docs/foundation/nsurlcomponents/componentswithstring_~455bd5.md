---
title: "componentsWithString:"
path: /documentation/foundation/nsurlcomponents/componentswithstring:
url: https://developer.apple.com/documentation/foundation/nsurlcomponents/componentswithstring:
kind: method
module: Foundation
platforms: "iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# componentsWithString:

*Type Method*

Returns a URL components object by parsing a URL in string form.

**Availability:** iOS 7.0+, iPadOS 7.0+, Mac Catalyst 13.1+, macOS 10.9+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```occ
+ (instancetype) componentsWithString:(NSString *) URLString;
```

## Parameters

- `URLString`: The URL string to parse.

## Return Value

Returns the new URL components object, or `nil` if the URL string could not be parsed.

## See Also

### Creating URL components

- [`componentsWithString:encodingInvalidCharacters:`](componentswithstring_encodinginvalidcharacters_~9d38fc.md) — Returns a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`componentsWithURL:resolvingAgainstBaseURL:`](componentswithurl_resolvingagainstbaseurl_~4baba7.md) — Returns a URL components object by parsing the URL from an `NSURL` object.
- [`init()`](init().md) — Creates a URL components object with all components left undefined.
- [`init(string:)`](init(string_)~61b880.md) — Creates a URL components object by parsing a URL in string form.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(url:resolvingAgainstBaseURL:)`](init(url_resolvingagainstbaseurl_)-3bbte~4f95cf.md) — Creates a URL components object by parsing the URL from an `NSURL` object.
