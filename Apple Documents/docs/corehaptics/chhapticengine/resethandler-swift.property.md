---
title: "resetHandler"
path: /documentation/corehaptics/chhapticengine/resethandler-swift.property
url: https://developer.apple.com/documentation/corehaptics/chhapticengine/resethandler-swift.property
kind: property
module: Core Haptics
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+"
---

# resetHandler

*Instance Property*

A block that the haptic engine calls after recovering from a haptic server error.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 14.0+, visionOS 1.0+

```swift
var resetHandler: CHHapticEngine.ResetHandler { get set }
```

## Discussion

If the handler has to reset itself after a server failure, the system calls this block asynchronously. In this block, release all haptic pattern players and recreate them. The system preserves [`CHHapticPattern`](../chhapticpattern.md) objects and [`CHHapticEngine`](../chhapticengine.md) properties across restarts. Consider trying to restart the engine inside the reset block.

**Swift**

```swift
self.hapticEngine.resetHandler = {
    print("Engine reset --> Restarting!")
    do {
        try self.hapticEngine.start()
    } catch {
        print("Failed to restart the engine: \(error)")
    }
}
```

**Objective-C**

```objc
self.hapticEngine.resetHandler = ^{ 
    NSLog(@"Engine reset --> Restarting!");
    [self.hapticEngine startAndReturnError:&error];
};
```

Callbacks to this block arrive on a non-main thread, so handle them in a thread-safe manner.

## See Also

### Handling Haptic Engine Resets

- [`CHHapticEngine.ResetHandler`](resethandler-swift.typealias.md) — A typealias for the block that the haptic engine calls after being reset.
