---
title: "standardError"
path: /documentation/foundation/nsuserunixtask/standarderror
url: https://developer.apple.com/documentation/foundation/nsuserunixtask/standarderror
kind: property
module: Foundation
platforms: "macOS 10.8+"
---

# standardError

*Instance Property*

The standard error stream.

**Availability:** macOS 10.8+

```swift
var standardError: FileHandle? { get set }
```

## Discussion

Setting to `nil` will bind the stream to `/dev/null`.

The default is `nil`.

## See Also

### Standard Unix Streams

- [`standardInput`](standardinput.md) — The standard input stream.
- [`standardOutput`](standardoutput.md) — The standard output stream.
