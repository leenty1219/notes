---
title: "makePlayer(with:)"
path: /documentation/corehaptics/chhapticengine/makeplayer(with:)
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/makeplayer(with:)
kind: method
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# makePlayer(with:)

*Instance Method*

Creates a standard haptic pattern player from a haptic pattern.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
func makePlayer(with pattern: CHHapticPattern) throws -> any CHHapticPatternPlayer
```

## Parameters

- `pattern`: The haptic pattern you’d like the player to play.

## Return Value

A new pattern player instance.

## Mentioned in

- [Playing a single-tap haptic pattern](../playing-a-single-tap-haptic-pattern.md)
- [Preparing your app to play haptics](../preparing-your-app-to-play-haptics.md)

## See Also

### Creating Haptic Pattern Players

- [`makeAdvancedPlayer(with:)`](makeadvancedplayer(with_)~a0b8cb.md) — Creates an advanced haptic pattern player from a haptic pattern.
