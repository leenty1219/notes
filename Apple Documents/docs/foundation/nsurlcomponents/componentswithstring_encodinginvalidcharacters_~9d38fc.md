---
title: "componentsWithString:encodingInvalidCharacters:"
path: /documentation/foundation/nsurlcomponents/componentswithstring:encodinginvalidcharacters:
url: https://developer.apple.com/documentation/foundation/nsurlcomponents/componentswithstring:encodinginvalidcharacters:
kind: method
module: Foundation
platforms: "iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+"
---

# componentsWithString:encodingInvalidCharacters:

*Type Method*

Returns a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.

**Availability:** iOS 17.0+, iPadOS 17.0+, Mac Catalyst 17.0+, macOS 14.0+, tvOS 17.0+, visionOS 1.0+, watchOS 10.0+

```occ
+ (instancetype) componentsWithString:(NSString *) URLString encodingInvalidCharacters:(BOOL) encodingInvalidCharacters;
```

## Parameters

- `URLString`: The URL string to parse.
- `encodingInvalidCharacters`: A Boolean value that indicates whether the initializer attempts to encode any invalid characters in `URLString`.

## Return Value

A URL components instance from the provided string, optionally with invalid characters percent-encoded.

## Discussion

If `encodingInvalidCharacters` is `true`, this initializer tries to encode the string to create a valid URL. If the URL string is still invalid after encoding, the method returns `nil`.

## See Also

### Creating URL components

- [`componentsWithString:`](componentswithstring_~455bd5.md) — Returns a URL components object by parsing a URL in string form.
- [`componentsWithURL:resolvingAgainstBaseURL:`](componentswithurl_resolvingagainstbaseurl_~4baba7.md) — Returns a URL components object by parsing the URL from an `NSURL` object.
- [`init()`](init().md) — Creates a URL components object with all components left undefined.
- [`init(string:)`](init(string_)~61b880.md) — Creates a URL components object by parsing a URL in string form.
- [`init(string:encodingInvalidCharacters:)`](init(string_encodinginvalidcharacters_)~f15d0d.md) — Creates a URL components instance from the provided string, optionally IDNA- and percent-encoding any invalid characters.
- [`init(url:resolvingAgainstBaseURL:)`](init(url_resolvingagainstbaseurl_)-3bbte~4f95cf.md) — Creates a URL components object by parsing the URL from an `NSURL` object.
