import AppKit
import ServiceManagement
import SwiftUI
import CoreLocation
import UserNotifications

let forest = Color(red:0.13,green:0.29,blue:0.20)
let cream = Color(red:0.99,green:0.98,blue:0.95)
let sage = Color(red:0.87,green:0.92,blue:0.80)

struct Widget: View {
    private static let logo = Bundle.main.url(forResource:"Washol-Hijau",withExtension:"png")
        .flatMap { NSImage(contentsOf:$0) }.map { Image(nsImage:$0) } ?? Image(systemName:"sunrise.fill")
    @ObservedObject var app: Salat
    var body: some View {
        VStack(spacing:14) {
            HStack {
                HStack(spacing:8) {
                    Self.logo.resizable().interpolation(.high)
                        .scaledToFit().frame(width:30,height:30).accessibilityHidden(true)
                    Text("Washol").font(.system(size:20,weight:.bold,design:.rounded))
                }.accessibilityElement(children:.combine).accessibilityAddTraits(.isHeader)
                Spacer()
                Button(action:app.hide) { Image(systemName:"minus").frame(width:32,height:30).contentShape(Rectangle()) }
                    .accessibilityLabel("Kembali ke menu bar").help("Kembali ke menu bar").keyboardShortcut("m")
            }
            if let next = app.next {
                VStack(spacing:6) {
                    Text(next.name + (!app.calendar.isDate(next.date,inSameDayAs:app.now) ? " besok" : "") + " pukul " + next.time)
                        .font(.headline)
                    Text(next.remaining(app.now)).font(.system(size:43,weight:.medium,design:.rounded)).monospacedDigit()
                    Text("menuju azan").foregroundStyle(sage)
                }.frame(maxWidth:.infinity).padding(.vertical,18)
                    .foregroundStyle(cream).background(forest,in:RoundedRectangle(cornerRadius:20))
                HStack {
                    Text("Perkiraan hari ini").bold()
                    Spacer()
                    Text(app.dateLabel)
                }.padding(.horizontal,6)
                VStack(spacing:2) {
                    ForEach(app.today) { p in
                        HStack(spacing:12) {
                            Image(systemName:p.icon).frame(width:20)
                            Text(p.name)
                            Spacer()
                            if p.date <= app.now { Image(systemName:"checkmark").font(.caption) }
                            Text(p.time).monospacedDigit()
                        }.fontWeight(next.id == p.id ? .bold : .medium)
                            .padding(.horizontal,14).frame(height:39)
                            .background(next.id == p.id ? sage : .clear,in:RoundedRectangle(cornerRadius:12))
                            .foregroundStyle(p.date <= app.now ? Color(red:0.30,green:0.43,blue:0.35) : forest)
                    }
                }
            } else {
                Image(systemName:"location.circle.fill").font(.system(size:48))
                Text(app.message).multilineTextAlignment(.center)
                Button("Perbarui lokasi",action:app.locate).buttonStyle(.borderedProminent).tint(forest)
            }
            Divider()
            HStack {
                Button(action:app.locate) { Label(app.locationText,systemImage:"location.fill").lineLimit(2).multilineTextAlignment(.leading).fixedSize(horizontal:false,vertical:true) }
                    .accessibilityHint("Perbarui lokasi")
                    .help(app.locationText + " • " + app.calendar.timeZone.identifier + " • Klik untuk memperbarui lokasi")
                Spacer()
                let notificationAction = app.notificationsEnabled ? "Matikan notifikasi" : "Aktifkan notifikasi"
                Button(action:app.toggleNotifications) {
                    Image(systemName:app.notificationsEnabled ? "bell.fill" : "bell.slash")
                        .frame(width:30,height:30).contentShape(Rectangle())
                }.accessibilityLabel(notificationAction)
                    .accessibilityValue(app.notificationsEnabled ? "Aktif" : "Nonaktif")
                    .help(notificationAction)
                Button("Keluar") { NSApp.terminate(nil) }.fixedSize()
            }.font(.callout)
            if app.denied && !app.notificationsMuted {
                Button("Aktifkan notifikasi di Pengaturan Sistem",action:app.openNotificationSettings).underline()
            }
        }.buttonStyle(.plain).foregroundStyle(forest).padding(20).frame(width:334)
            .background(cream,in:RoundedRectangle(cornerRadius:24)).environment(\.colorScheme,.light)
    }
}

class Panel: NSPanel {
    override var canBecomeKey: Bool { true }
    override func cancelOperation(_ sender: Any?) { orderOut(nil) }
}

@main
class Salat: NSObject, NSApplicationDelegate, ObservableObject, CLLocationManagerDelegate, UNUserNotificationCenterDelegate {
    static func main() {
        // Maintenance only. Do not start location services or enqueue any new alerts.
        if CommandLine.arguments.contains("--retire") || CommandLine.arguments.contains("--migration-status") {
            let retire = CommandLine.arguments.contains("--retire")
            let login = SMAppService.mainApp
            let center = UNUserNotificationCenter.current()
            if retire {
                if login.status == .enabled || login.status == .requiresApproval {
                    do { try login.unregister() }
                    catch { print(error.localizedDescription); exit(1) }
                }
                UserDefaults.standard.set(true, forKey:"notificationsMuted")
                center.removeAllPendingNotificationRequests()
            }
            let muted = UserDefaults.standard.bool(forKey:"notificationsMuted")
            print("loginEnabled=\(login.status == .enabled) muted=\(muted)")
            center.getPendingNotificationRequests { pending in
                print("pending=\(pending.count)")
                exit(retire && !pending.isEmpty ? 1 : 0)
            }
            DispatchQueue.main.asyncAfter(deadline: .now() + 10) { exit(2) }
            dispatchMain()
        }
        if CommandLine.arguments.contains("--enable-login") || CommandLine.arguments.contains("--login-status") {
            let service = SMAppService.mainApp
            if CommandLine.arguments.contains("--enable-login"), service.status == .notRegistered || service.status == .notFound {
                do { try service.register() }
                catch { print(error as NSError) }
            }
            switch service.status {
            case .enabled: print("enabled")
            case .requiresApproval: print("requiresApproval")
            case .notRegistered: print("notRegistered")
            default: print("unavailable")
            }
            return
        }
        let app = NSApplication.shared
        app.setActivationPolicy(.accessory)
        let delegate = Salat()
        app.delegate = delegate
        withExtendedLifetime(delegate) { app.run() }
    }
    let manager = CLLocationManager()
    let center = UNUserNotificationCenter.current()
    let status = NSStatusBar.system.statusItem(withLength:NSStatusItem.variableLength)
    let panel = Panel(contentRect:.zero,styleMask:[.borderless],backing:.buffered,defer:false)
    let strip = StripIndicator()
    let touch = NSButton(title:"Washol",target:nil,action:nil)
    @Published var now = Date()
    @Published var message = "Izinkan akses lokasi untuk melihat jadwal salat di sekitar Mac ini."
    let geocoder = CLGeocoder()
    var lookupID = UUID()
    var lastPlace: (point: CLLocation, name: String, zone: TimeZone?)?
    @Published var locationText = "Mencari kota…"
    var calendar: Calendar { schedule?.calendar ?? .current }
    var dateLabel: String {
        var format = Date.FormatStyle.dateTime.weekday(.wide).day().month(.wide).locale(Locale(identifier:"id_ID"))
        format.timeZone = calendar.timeZone
        return now.formatted(format)
    }
    @Published var allowed = false
    @Published var denied = false
    @Published private(set) var notificationsMuted = UserDefaults.standard.bool(forKey:"notificationsMuted") {
        didSet { UserDefaults.standard.set(notificationsMuted,forKey:"notificationsMuted") }
    }
    var notificationsEnabled: Bool { allowed && !notificationsMuted }
    var schedule: Schedule?
    var entries: [Prayer] = []
    var today: [Prayer] { entries.filter { calendar.isDate($0.date,inSameDayAs:now) } }
    var next: Prayer? { entries.first { $0.date > now } }
    var lastRequest = Date.distantPast
    func applicationDidFinishLaunching(_ notification: Notification) {
        status.button?.target = self
        status.button?.action = #selector(toggle)
        status.button?.imagePosition = .imageOnly
        panel.level = .popUpMenu
        panel.isOpaque = false
        panel.backgroundColor = .clear
        panel.hasShadow = true
        panel.hidesOnDeactivate = true
        panel.collectionBehavior = [.moveToActiveSpace,.fullScreenAuxiliary]
        panel.contentView = NSHostingView(rootView:Widget(app:self))
        let bar = NSTouchBar()
        let id = NSTouchBarItem.Identifier("id.imangainer.countdown")
        let item = NSCustomTouchBarItem(identifier:id)
        touch.bezelColor = NSColor(forest)
        touch.target = self
        touch.action = #selector(toggle)
        touch.widthAnchor.constraint(equalToConstant:235).isActive = true
        item.view = touch
        bar.templateItems = [item]
        bar.defaultItemIdentifiers = [.flexibleSpace,id,.flexibleSpace]
        panel.touchBar = bar
        strip.install(target:self,action:#selector(toggle))
        center.delegate = self
        manager.desiredAccuracy = kCLLocationAccuracyKilometer
        manager.delegate = self
        NSWorkspace.shared.notificationCenter.addObserver(self,selector:#selector(didWake),name:NSWorkspace.didWakeNotification,object:nil)
        NotificationCenter.default.addObserver(self,selector:#selector(refreshZone),name:.NSSystemTimeZoneDidChange,object:nil)
        tick()
        show()
        Timer.scheduledTimer(withTimeInterval:1,repeats:true) { [weak self] _ in self?.tick() }
    }
    @objc func didWake() { strip.show(); locate(); tick() }
    func applicationWillTerminate(_ notification: Notification) { strip.remove() }
    func applicationShouldHandleReopen(_ sender: NSApplication, hasVisibleWindows flag: Bool) -> Bool {
        show()
        return true
    }
    func applicationDidResignActive(_ notification: Notification) { hide() }
    @objc func toggle() { panel.isVisible ? hide() : show() }
    func hide() { panel.orderOut(nil) }
    func show() {
        NSApp.activate(ignoringOtherApps:true)
        position()
        panel.makeKeyAndOrderFront(nil)
        checkPermissions()
    }
    func position() {
        guard let window = status.button?.window, let screen = window.screen, let view = panel.contentView else { return }
        let area = screen.visibleFrame
        let size = view.fittingSize
        let x = max(area.minX+6,min(window.frame.midX-size.width/2,area.maxX-size.width-6))
        panel.setFrame(NSRect(x:x,y:area.maxY-size.height-6,width:size.width,height:size.height),display:true)
    }
    func tick() {
        let previous = now
        now = Date()
        if !calendar.isDate(previous,inSameDayAs:now) { rebuild() }
        if now.timeIntervalSince(lastRequest) > 1800 { locate() }
        let title = next.map { $0.name + "  " + $0.remaining(now) } ?? "Washol"
        status.button?.image = Indicator.menu(title)
        status.button?.setAccessibilityLabel(title)
        strip.update(next)
        touch.title = next.map { title + "  •  " + $0.time } ?? title
        if panel.isVisible { position() }
    }
    @objc func refreshZone() { rebuild(); locate() }
    @objc func locate() {
        lastRequest = Date()
        if manager.authorizationStatus == .denied || manager.authorizationStatus == .restricted {
            locationManagerDidChangeAuthorization(manager)
            return
        }
        if manager.authorizationStatus == .notDetermined { manager.startUpdatingLocation() }
        else { manager.requestLocation() }
    }
    func locationManagerDidChangeAuthorization(_ manager: CLLocationManager) {
        switch manager.authorizationStatus {
        case .denied,.restricted:
            lookupID = UUID()
            geocoder.cancelGeocode()
            lastPlace = nil
            schedule = nil
            locationText = "Lokasi nonaktif"
            message = "Aktifkan Layanan Lokasi untuk Washol di Pengaturan Sistem → Privasi & Keamanan."
            rebuild()
        case .notDetermined: break
        default: manager.stopUpdatingLocation(); locate()
        }
    }
    func locationManager(_ manager: CLLocationManager, didFailWithError error: Error) {
        if manager.authorizationStatus == .denied { locationManagerDidChangeAuthorization(manager); return }
        message = "Lokasi belum tersedia. Pastikan Wi-Fi dan Layanan Lokasi aktif."
        lookupID = UUID()
        geocoder.cancelGeocode()
        locationText = schedule == nil ? "Coba lagi" : (lastPlace.map { $0.name + " (terakhir)" } ?? "Lokasi terakhir")
        lastRequest = Date().addingTimeInterval(-1680)
    }
    func locationManager(_ manager: CLLocationManager, didUpdateLocations locations: [CLLocation]) {
        guard let point = locations.last, point.horizontalAccuracy >= 0 else { return }
        manager.stopUpdatingLocation()
        let id = UUID()
        lookupID = id
        geocoder.cancelGeocode()
        if let old = lastPlace, old.point.distance(from: point) > 500 { lastPlace = nil }
        locationText = lastPlace?.name ?? "Mencari kota…"
        updateSchedule(point, zone:lastPlace?.zone)
        if !allowed && !denied && !notificationsMuted { requestNotificationPermission() }
        geocoder.reverseGeocodeLocation(point, preferredLocale:Locale(identifier:"id_ID")) { [weak self] places, _ in
            guard let self, self.lookupID == id else { return }
            let place = places?.first
            let zone = place?.timeZone ?? self.lastPlace?.zone
            let name = placeLabel(city:place?.locality, district:place?.subAdministrativeArea,
                                  region:place?.administrativeArea, country:place?.country)
            if let name { self.lastPlace = (point, name, zone) }
            self.locationText = name ?? self.lastPlace?.name ?? "Kota belum diketahui"
            if zone == nil || name == nil { self.lastRequest = Date().addingTimeInterval(-1680) }
            if let zone, zone != self.calendar.timeZone { self.updateSchedule(point, zone:zone) }
        }
    }
    func updateSchedule(_ point: CLLocation, zone: TimeZone?) {
        var local = Calendar(identifier:.gregorian)
        local.timeZone = zone ?? .current
        schedule = Schedule(latitude:point.coordinate.latitude,longitude:point.coordinate.longitude,calendar:local)
        rebuild()
    }
    func rebuild() {
        entries = []
        center.removeAllPendingNotificationRequests()
        guard let schedule else { return }
        let start = calendar.startOfDay(for:Date())
        for i in 0..<12 {
            let date = calendar.date(byAdding:.day,value:i,to:start)!
            let prayers = schedule.day(date)
            if prayers.isEmpty { break }
            entries += prayers
        }
        if entries.isEmpty { message = "Jadwal belum dapat dihitung untuk lokasi ini." }
        enqueue()
    }
    func checkPermissions() {
        center.getNotificationSettings { settings in
            DispatchQueue.main.async {
                self.allowed = settings.authorizationStatus == .authorized
                self.denied = settings.authorizationStatus == .denied
                self.enqueue()
            }
        }
    }
    func toggleNotifications() {
        if notificationsEnabled {
            notificationsMuted = true
            center.removeAllPendingNotificationRequests()
            return
        }
        notificationsMuted = false
        if denied {
            openNotificationSettings()
        } else if allowed {
            enqueue()
        } else {
            requestNotificationPermission()
        }
    }
    func openNotificationSettings() {
        NSWorkspace.shared.open(URL(string:"x-apple.systempreferences:com.apple.Notifications-Settings.extension")!)
    }
    func requestNotificationPermission() {
        center.requestAuthorization(options:[.alert,.sound]) { _,_ in self.checkPermissions() }
    }
    func enqueue() {
        guard notificationsEnabled else { return }
        for p in entries where p.date > Date() {
            let content = UNMutableNotificationContent()
            content.title = "Waktu " + p.name
            content.body = "Sudah masuk waktu salat " + p.name + " • " + p.time
            content.sound = .default
            var components = calendar.dateComponents([.year,.month,.day,.hour,.minute,.second],from:p.date)
            components.timeZone = calendar.timeZone
            let trigger = UNCalendarNotificationTrigger(dateMatching:components,repeats:false)
            center.add(UNNotificationRequest(identifier:String(p.date.timeIntervalSince1970),content:content,trigger:trigger))
        }
    }
    func userNotificationCenter(_ center: UNUserNotificationCenter, willPresent notification: UNNotification, withCompletionHandler completionHandler: @escaping (UNNotificationPresentationOptions) -> Void) {
        DispatchQueue.main.async {
            completionHandler(self.notificationsMuted ? [] : [.banner,.sound])
        }
    }
}
