---
title: "parse()"
path: /documentation/foundation/xmlparser/parse()
url: https://developer.apple.com/documentation/foundation/xmlparser/parse()
kind: method
module: Foundation
platforms: "iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+"
---

# parse()

*Instance Method*

Starts the event-driven parsing operation.

**Availability:** iOS 2.0+, iPadOS 2.0+, Mac Catalyst 13.0+, macOS 10.0+, tvOS 9.0+, visionOS 1.0+, watchOS 2.0+

```swift
func parse() -> Bool
```

## Return Value

[`true`](../../swift/true.md) if the parsing operation succeeds; [`false`](../../swift/false.md) if an error occurs or if the parsing operation aborts.

## See Also

### Parsing

- [`abortParsing()`](abortparsing().md) — Stops the parser object.
- [`parserError`](parsererror.md) — An [`NSError`](../nserror.md) object from which you can obtain information about a parsing error.
