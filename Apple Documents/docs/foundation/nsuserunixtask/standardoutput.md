---
title: "standardOutput"
path: /documentation/foundation/nsuserunixtask/standardoutput
url: https://developer.apple.com/documentation/foundation/nsuserunixtask/standardoutput
kind: property
module: Foundation
platforms: "macOS 10.8+"
---

# standardOutput

*Instance Property*

The standard output stream.

**Availability:** macOS 10.8+

```swift
var standardOutput: FileHandle? { get set }
```

## Discussion

Setting to `nil` will bind the stream to `/dev/null`.

The default is `nil`.

## See Also

### Standard Unix Streams

- [`standardError`](standarderror.md) — The standard error stream.
- [`standardInput`](standardinput.md) — The standard input stream.
