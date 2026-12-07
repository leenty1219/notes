---
title: "matchedTransitionSource(id:in:)"
path: /documentation/swiftui/customizabletoolbarcontent/matchedtransitionsource(id:in:)
url: https://developer.apple.com/documentation/swiftui/customizabletoolbarcontent/matchedtransitionsource(id:in:)
kind: method
module: SwiftUI
platforms: "iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+"
---

# matchedTransitionSource(id:in:)

*Instance Method*

Identifies this toolbar content as the source of a navigation transition, such as a zoom transition.

**Availability:** iOS 26.0+, iPadOS 26.0+, Mac Catalyst 26.0+

```swift
nonisolated func matchedTransitionSource(id: some Hashable, in namespace: Namespace.ID) -> some CustomizableToolbarContent

```

## Parameters

- `id`: The identifier, often derived from the identifier of the data being displayed by the toolbar content.
- `namespace`: The namespace in which defines the `id`. New namespaces are created by adding an [`Namespace`](../namespace.md) variable to a [`View`](../view.md) or [`ToolbarContent`](../toolbarcontent.md) type and reading its value in the type’s body method.

## Discussion

Use this modifier in conjunction with [`navigationTransition(_:)`](../view/navigationtransition(__)~049ae7.md) to provide a source for the transition effect:

```swift
struct ContentView: View {
    @State private var isPresented = false
    @Namespace private var namespace

    var body: some View {
        NavigationStack {
            DetailView()
                .toolbar {
                    ToolbarItem(placement: .topBarTrailing) {
                        Button("Show Sheet", systemImage: "globe") {
                            isPresented = true
                        }
                    }
                    .matchedTransitionSource(
                        id: "world", in: namespace)
                }
                .sheet(isPresented: $isPresented) {
                    SheetView()
                        .navigationTransition(
                            .zoom(sourceID: "world", in: namespace))
                }
        }
    }
}
```
