// Gate K (look only): list the Bluetooth LE services and characteristics the GMK87 publishes.
//
// Reads the keyboard's service *list* (GATT discovery) and nothing else: it reads no values,
// writes nothing, subscribes to nothing. There is no write call anywhere in this file.
// Finds the keyboard among peripherals macOS already has connected, so no pairing happens.
//
// Run (the terminal app will ask for Bluetooth permission the first time):
//   swift research/tools/ble_services.swift

import CoreBluetooth
import Foundation

let NAME_PREFIX = "ZUOYA GMK87"
/// Services keyboards commonly advertise; used only to ask macOS which connected devices exist.
let PROBE: [CBUUID] = ["1812", "180A", "180F", "1800", "1801"].map { CBUUID(string: $0) }

final class Lister: NSObject, CBCentralManagerDelegate, CBPeripheralDelegate {
    var central: CBCentralManager!
    var keyboard: CBPeripheral?
    var pending = 0

    override init() {
        super.init()
        central = CBCentralManager(delegate: self, queue: nil)
    }

    func centralManagerDidUpdateState(_ c: CBCentralManager) {
        guard c.state == .poweredOn else {
            print("Bluetooth state: \(c.state.rawValue) (5 = on; 3 = permission denied)")
            if c.state == .unauthorized { exit(2) }
            return
        }
        let connected = c.retrieveConnectedPeripherals(withServices: PROBE)
        print("Connected BLE devices macOS reports: \(connected.map { $0.name ?? "?" })")
        guard let kb = connected.first(where: { ($0.name ?? "").hasPrefix(NAME_PREFIX) }) else {
            print("No \(NAME_PREFIX) among them. Is the keyboard on Bluetooth and connected?")
            exit(1)
        }
        keyboard = kb
        kb.delegate = self
        print("Found \(kb.name ?? "?") (\(kb.identifier)); asking for its service list…")
        c.connect(kb)
    }

    func centralManager(_ c: CBCentralManager, didConnect p: CBPeripheral) {
        p.discoverServices(nil)
    }

    func centralManager(_ c: CBCentralManager, didFailToConnect p: CBPeripheral, error: Error?) {
        print("Couldn't attach: \(error?.localizedDescription ?? "unknown")")
        exit(1)
    }

    func peripheral(_ p: CBPeripheral, didDiscoverServices error: Error?) {
        if let error { print("Service discovery failed: \(error.localizedDescription)"); exit(1) }
        let services = p.services ?? []
        print("\n\(services.count) services:")
        pending = services.count
        for s in services {
            p.discoverCharacteristics(nil, for: s)
        }
        if pending == 0 { finish() }
    }

    func peripheral(_ p: CBPeripheral, didDiscoverCharacteristicsFor s: CBService, error: Error?) {
        print("\nService \(s.uuid.uuidString)  \(s.uuid)\(s.isPrimary ? "" : " (secondary)")")
        if let error { print("  (characteristics hidden: \(error.localizedDescription))") }
        for ch in s.characteristics ?? [] {
            print("  char \(ch.uuid.uuidString)  \(ch.uuid)  [\(props(ch.properties))]")
        }
        pending -= 1
        if pending == 0 { finish() }
    }

    func finish() {
        if let kb = keyboard { central.cancelPeripheralConnection(kb) } // drops only this app's use; the system keeps the keyboard connected
        print("\nDone. Nothing was read or written.")
        exit(0)
    }
}

func props(_ p: CBCharacteristicProperties) -> String {
    var out: [String] = []
    if p.contains(.read) { out.append("read") }
    if p.contains(.write) { out.append("write") }
    if p.contains(.writeWithoutResponse) { out.append("writeNoResp") }
    if p.contains(.notify) { out.append("notify") }
    if p.contains(.indicate) { out.append("indicate") }
    return out.joined(separator: ",")
}

let lister = Lister()
DispatchQueue.main.asyncAfter(deadline: .now() + 20) {
    print("Timed out after 20 s.")
    exit(3)
}
RunLoop.main.run()
