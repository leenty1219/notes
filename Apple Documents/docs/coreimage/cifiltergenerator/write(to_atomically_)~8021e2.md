---
title: "write(to:atomically:)"
path: /documentation/coreimage/cifiltergenerator/write(to:atomically:)
url: https://developer.apple.com/documentation/coreimage/cifiltergenerator/write(to:atomically:)
kind: method
module: Core Image
platforms: "macOS 10.5+"
---

# write(to:atomically:)

*Instance Method*

Archives a filter generator object to a filter generator file.

**Availability:** macOS 10.5+

```swift
func write(to aURL: URL, atomically flag: Bool) -> Bool
```

## Parameters

- `aURL`: A  location for the file generator file.
- `flag`: Pass `true` to specify that Core Image should create an interim file to avoid overwriting an existing file.

## Return Value

Returns `true` if the object is successfully archived to the file.

## Discussion

Use this method to save your filter chain to a file for later use.
