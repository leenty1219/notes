---
title: "init(contentsOf:)"
path: /documentation/coreimage/cifiltergenerator/init(contentsof:)
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/init(contentsof:)
kind: init
module: Core Image
platforms: "macOS 10.5+"
---

# init(contentsOf:)

*Initializer*

Initializes a filter generator object with the contents of a filter generator file.

**Availability:** macOS 10.5+

```swift
init?(contentsOf aURL: URL)
```

## Parameters

- `aURL`: The location of a filter generator file.

## Return Value

The initialized [`CIFilterGenerator`](../cifiltergenerator.md) object. Returns `nil` if the file can’t be read.
