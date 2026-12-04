---
title: "delay(_:)"
path: /documentation/swiftui/animation/delay(_:)
url: https://developer.apple.com/documentation/swiftui/animation/delay(_:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# delay(_:)

*Instance Method*

Delays the start of the animation by the specified number of seconds.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func delay(_ delay: TimeInterval) -> Animation
```

## Parameters

- `delay`: The number of seconds to delay the start of the animation.

## Return Value

An animation with a delayed start.

## Discussion

Use this method to delay the start of an animation. For example, the following code animates the height change of two capsules. Animation of the first [`Capsule`](../capsule.md) begins immediately. However, animation of the second one doesn’t begin until a half second later.

```swift
struct ContentView: View {
    @State private var adjustBy = 100.0

    var body: some View {
        VStack(spacing: 40) {
            HStack(alignment: .bottom) {
                Capsule()
                    .frame(width: 50, height: 175 - adjustBy)
                    .animation(.easeInOut, value: adjustBy)
                Capsule()
                    .frame(width: 50, height: 175 + adjustBy)
                    .animation(.easeInOut.delay(0.5), value: adjustBy)
            }

            Button("Animate") {
                adjustBy *= -1
            }
        }
    }
}
```

## See Also

### Configuring an animation

- [`repeatCount(_:autoreverses:)`](repeatcount(__autoreverses_)~8c0168.md) — Repeats the animation for a specific number of times.
- [`repeatForever(autoreverses:)`](repeatforever(autoreverses_)~9e6a54.md) — Repeats the animation for the lifespan of the view containing the animation.
- [`speed(_:)`](speed(__)~e9ebe4.md) — Changes the duration of an animation by adjusting its speed.
