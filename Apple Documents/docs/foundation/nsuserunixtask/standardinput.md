---
title: "standardInput"
path: /documentation/foundation/nsuserunixtask/standardinput
url: https://developer.apple.com/documentation/foundation/nsuserunixtask/standardinput
kind: property
module: Foundation
platforms: "macOS 10.8+"
---

# standardInput

*Instance Property*

The standard input stream.

**Availability:** macOS 10.8+

```swift
var standardInput: FileHandle? { get set }
```

## Discussion

Setting to `nil` will bind the stream to `/dev/null`.

The default is `nil`.

## See Also

### Standard Unix Streams

- [`standardError`](standarderror.md) — The standard error stream.
- [`standardOutput`](standardoutput.md) — The standard output stream.
