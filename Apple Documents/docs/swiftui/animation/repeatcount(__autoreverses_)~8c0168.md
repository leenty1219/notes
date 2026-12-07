---
title: "repeatCount(_:autoreverses:)"
path: /documentation/swiftui/animation/repeatcount(_:autoreverses:)
url: https://developer.apple.com/documentation/swiftui/animation/repeatcount(_:autoreverses:)
kind: method
module: SwiftUI
platforms: "iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+"
---

# repeatCount(_:autoreverses:)

*Instance Method*

Repeats the animation for a specific number of times.

**Availability:** iOS 13.0+, iPadOS 13.0+, Mac Catalyst 13.0+, macOS 10.15+, tvOS 13.0+, visionOS 1.0+, watchOS 6.0+

```swift
func repeatCount(_ repeatCount: Int, autoreverses: Bool = true) -> Animation
```

## Parameters

- `repeatCount`: The number of times that the animation repeats. Each repeated sequence starts at the beginning when `autoreverse` is `false`.
- `autoreverses`: A Boolean value that indicates whether the animation sequence plays in reverse after playing forward. Autoreverse counts towards the `repeatCount`. For instance, a `repeatCount` of one plays the animation forward once, but it doesn’t play in reverse even if `autoreverse` is `true`. When `autoreverse` is `true` and `repeatCount` is `2`, the animation moves forward, then reverses, then stops.

## Return Value

An animation that repeats for specific number of times.

## Discussion

Use this method to repeat the animation a specific number of times. For example, in the following code, the animation moves a truck from one edge of the view to the other edge. It repeats this animation three times.

```swift
struct ContentView: View {
    @State private var driveForward = true

    private var driveAnimation: Animation {
        .easeInOut
        .repeatCount(3, autoreverses: true)
        .speed(0.5)
    }

    var body: some View {
        VStack(alignment: driveForward ? .leading : .trailing, spacing: 40) {
            Image(systemName: "box.truck")
                .font(.system(size: 48))
                .animation(driveAnimation, value: driveForward)

            HStack {
                Spacer()
                Button("Animate") {
                    driveForward.toggle()
                }
                Spacer()
            }
        }
    }
}
```

The first time the animation runs, the truck moves from the leading edge to the trailing edge of the view. The second time the animation runs, the truck moves from the trailing edge to the leading edge because `autoreverse` is `true`. If `autoreverse` were `false`, the truck would jump back to leading edge before moving to the trailing edge. The third time the animation runs, the truck moves from the leading to the trailing edge of the view.

## See Also

### Configuring an animation

- [`delay(_:)`](delay(__)~2b0911.md) — Delays the start of the animation by the specified number of seconds.
- [`repeatForever(autoreverses:)`](repeatforever(autoreverses_)~9e6a54.md) — Repeats the animation for the lifespan of the view containing the animation.
- [`speed(_:)`](speed(__)~e9ebe4.md) — Changes the duration of an animation by adjusting its speed.
