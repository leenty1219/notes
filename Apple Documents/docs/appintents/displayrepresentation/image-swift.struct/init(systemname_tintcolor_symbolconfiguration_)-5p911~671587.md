---
title: "init(systemName:tintColor:symbolConfiguration:)"
path: /documentation/appintents/displayrepresentation/image-swift.struct/init(systemname:tintcolor:symbolconfiguration:)-5p911
url: https://developer.apple.com/documentation/appintents/displayrepresentation/image-swift.struct/init(systemname:tintcolor:symbolconfiguration:)-5p911
kind: init
module: AppIntents
platforms: "macOS 13.0+"
---

# init(systemName:tintColor:symbolConfiguration:)

*Initializer*

Creates an image object backed by the given SF Symbol name, with optional configuration options.

**Availability:** macOS 13.0+

```swift
init?(systemName name: String, tintColor: NSColor? = nil, symbolConfiguration: NSImage.SymbolConfiguration? = nil)
```

## Parameters

- `systemName`: Name of the SF Symbol
- `tintColor`: An optional UIColor to tint the icon
- `symbolConfiguration`: An optional symbol configuration
