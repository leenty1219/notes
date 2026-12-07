---
title: "makeAdvancedPlayer(with:)"
path: /documentation/corehaptics/chhapticengine/makeadvancedplayer(with:)
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/makeadvancedplayer(with:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# makeAdvancedPlayer(with:)

*Instance Method*

Creates an advanced haptic pattern player from a haptic pattern.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func makeAdvancedPlayer(with pattern: CHHapticPattern) throws -> any CHHapticAdvancedPatternPlayer
```

## Parameters

- `pattern`: The haptic pattern you’d like the player to play.

## Return Value

A new advanced pattern player instance.

## See Also

### Creating Haptic Pattern Players

- [`makePlayer(with:)`](makeplayer(with_)~5c9882.md) — Creates a standard haptic pattern player from a haptic pattern.
