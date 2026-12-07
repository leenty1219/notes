---
title: "fragment(_:)"
path: /documentation/foundation/url/parsestrategy/fragment(_:)
url: https://developer.apple.com/documentation/foundation/url/parsestrategy/fragment(_:)
kind: method
module: Foundation
platforms: "iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+"
---

# fragment(_:)

*Instance Method*

Modifies a parse strategy to parse a URL’s fragment component in accordance with the provided behavior.

**Availability:** iOS 16.0+, iPadOS 16.0+, Mac Catalyst 16.0+, macOS 13.0+, tvOS 16.0+, visionOS 1.0+, watchOS 9.0+

```swift
func fragment(_ strategy: URL.ParseStrategy.ComponentParseStrategy<String> = .optional) -> URL.ParseStrategy
```

## Parameters

- `strategy`: A strategy for parsing the fragment component.

## Return Value

A modified [`URL.ParseStrategy`](../parsestrategy.md) that incorporates the specified behavior.

## See Also

### Customizing strategy behavior

- [`scheme(_:)`](scheme(__)~f72276.md) — Modifies a parse strategy to parse a URL’s scheme component in accordance with the provided behavior.
- [`user(_:)`](user(__)~2d921e.md) — Modifies a parse strategy to parse a URL’s user component in accordance with the provided behavior.
- [`password(_:)`](password(__)~f4c3ce.md) — Modifies a parse strategy to parse a URL’s password component in accordance with the provided behavior.
- [`host(_:)`](host(__)~565a6d.md) — Modifies a parse strategy to parse a URL’s host component in accordance with the provided behavior.
- [`port(_:)`](port(__)~d87b0c.md) — Modifies a parse strategy to parse a URL’s port component in accordance with the provided behavior.
- [`path(_:)`](path(__)~c69818.md) — Modifies a parse strategy to parse a URL’s path component in accordance with the provided behavior.
- [`query(_:)`](query(__)~d49463.md) — Modifies a parse strategy to parse a URL’s query component in accordance with the provided behavior.
- [`URL.ParseStrategy.ComponentParseStrategy`](componentparsestrategy.md) — The strategy used to parse one component of a URL.
