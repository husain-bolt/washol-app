import AppKit

enum Indicator {
    private static let green = NSColor(srgbRed:0.09,green:0.43,blue:0.26,alpha:1)

    private static func label(_ value:String, size:CGFloat) -> NSAttributedString {
        NSAttributedString(string:value, attributes:[
            .font:NSFont.monospacedDigitSystemFont(ofSize:size,weight:.semibold),
            .foregroundColor:NSColor.white
        ])
    }

    private static func badge(width:CGFloat, height:CGFloat, lines:[NSAttributedString]) -> NSImage {
        let image = NSImage(size:NSSize(width:width,height:height),flipped:false) { rect in
            green.setFill()
            NSBezierPath(roundedRect:rect,xRadius:6,yRadius:6).fill()
            let row = rect.height / CGFloat(lines.count)
            for (i,line) in lines.enumerated() {
                let size = line.size()
                let y = rect.height - row * (CGFloat(i)+0.5)
                line.draw(at:NSPoint(x:round(rect.midX-size.width/2),y:round(y-size.height/2)))
            }
            return true
        }
        image.isTemplate = false
        return image
    }

    static func menu(_ title:String) -> NSImage {
        let text = label(title,size:13)
        return badge(width:ceil(text.size().width)+18,height:20,lines:[text])
    }

    static func strip(_ prayer:Prayer?) -> NSImage {
        let lines = prayer.map { [label($0.name,size:11),label($0.time,size:12)] } ?? [label("Washol",size:11)]
        return badge(width:54,height:28,lines:lines)
    }
}

// Optional private macOS integration. The standard panel Touch Bar works independently.
final class StripIndicator {
    private let item = NSCustomTouchBarItem(identifier:.init("id.imangainer.Washol.nextPrayer"))
    private let button = NSButton()
    private var previous = ""
    private typealias SetPresence = @convention(c) (CFString, Bool) -> Void
    private var presence: SetPresence?

    func install(target:AnyObject, action:Selector) {
        let add = NSSelectorFromString("addSystemTrayItem:")
        guard NSTouchBarItem.responds(to:add),
              let framework = dlopen("/System/Library/PrivateFrameworks/DFRFoundation.framework/DFRFoundation", RTLD_LAZY),
              let symbol = dlsym(framework,"DFRElementSetControlStripPresenceForIdentifier") else { return }
        presence = unsafeBitCast(symbol,to:SetPresence.self)
        button.isBordered = false
        button.imagePosition = .imageOnly
        button.imageScaling = .scaleProportionallyDown
        button.target = target
        button.action = action
        update(nil)
        item.view = button
        _ = NSTouchBarItem.perform(add,with:item)
        show()
        if CommandLine.arguments.contains("--verify-strip"),
           let getter = dlsym(framework,"DFRElementGetControlStripPresenceForIdentifier") {
            let check = unsafeBitCast(getter,to:(@convention(c)(CFString)->Bool).self)
            DispatchQueue.main.asyncAfter(deadline:.now()+3) { [self] in
                let present = check(item.identifier.rawValue as CFString)
                let report = "presence=\(present) size=\(button.bounds.size) window=\(button.window != nil) visible=\(button.window?.isVisible == true)"
                try? report.write(to:FileManager.default.temporaryDirectory.appendingPathComponent("Washol-strip-check.txt"),atomically:true,encoding:.utf8)
            }
        }
    }

    func show() { presence?(item.identifier.rawValue as CFString,true) }

    func remove() {
        guard let presence else { return }
        presence(item.identifier.rawValue as CFString,false)
        let remove = NSSelectorFromString("removeSystemTrayItem:")
        if NSTouchBarItem.responds(to:remove) { _ = NSTouchBarItem.perform(remove,with:item) }
    }

    func update(_ prayer:Prayer?) {
        let title = prayer.map { $0.name + " pukul " + $0.time } ?? "Washol"
        guard title != previous else { return }
        previous = title
        button.image = Indicator.strip(prayer)
        button.setAccessibilityLabel(title)
    }
}
