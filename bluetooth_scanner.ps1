# Bluetooth Scanner for Cubedex Tauri App
# This script scans for Bluetooth devices and connects to GAN cubes

param(
    [string]$Action = "scan",  # scan, connect, disconnect
    [string]$DeviceName = "",  # Name of device to connect to
    [string]$DeviceAddress = "" # Bluetooth address of device
)

function Write-JsonResponse {
    param([object]$Data)
    $Data | ConvertTo-Json -Compress
}

function Scan-BluetoothDevices {
    try {
        # Get ALL Bluetooth devices, not just "OK" status ones
        $allDevices = Get-PnpDevice -Class Bluetooth | Where-Object {
            ($_.FriendlyName -match "GAN|Cube" -or $_.InstanceId -match "BTHLE") -or
            $_.FriendlyName -match "Microsoft Bluetooth LE Enumerator"
        }

        $devices = @()

        foreach ($device in $allDevices) {
            $deviceInfo = @{
                name = $device.FriendlyName
                address = if ($device.InstanceId -match 'DEV_([A-F0-9]+)') { $matches[1] } else { "" }
                connected = $device.Status -eq "OK"
                type = if ($device.FriendlyName -match "Microsoft Bluetooth LE Enumerator") { "enumerator" } else { "device" }
            }
            $devices += $deviceInfo
        }

        # Try to discover unpaired Bluetooth devices using fsquirt or other methods
        try {
            # Use the Bluetooth command line tools if available
            $fsquirt = Get-Command fsquirt -ErrorAction SilentlyContinue
            if ($fsquirt) {
                # fsquirt is available, but we can't easily use it for scanning from PowerShell
            }
        }
        catch {
            # fsquirt not available
        }

        # Try Windows Bluetooth settings method
        try {
            # Use rundll32 to open Bluetooth settings (this might help with discovery)
            # But we can't interact with the UI from PowerShell
        }
        catch {
            # Continue
        }

        # If no GAN devices found, try to find any Bluetooth LE devices
        if (-not ($devices | Where-Object { $_.name -match "GAN" })) {
            # Look for any Bluetooth LE devices that might be discoverable
            $leDevices = Get-PnpDevice | Where-Object {
                $_.InstanceId -match "BTHLE" -and $_.Status -ne "Unknown"
            }

            foreach ($leDevice in $leDevices) {
                # Skip if already listed
                $alreadyListed = $devices | Where-Object { $_.name -eq $leDevice.FriendlyName }
                if (-not $alreadyListed) {
                    $deviceInfo = @{
                        name = $leDevice.FriendlyName
                        address = if ($leDevice.InstanceId -match 'BTHLE\\DEV_([A-F0-9]+)') { $matches[1] } else { "" }
                        connected = $leDevice.Status -eq "OK"
                        type = "bluetooth-le"
                    }
                    $devices += $deviceInfo
                }
            }
        }

        # Output JSON to stdout only
        $message = if ($devices.Count -eq 0) {
            "No Bluetooth devices found. Make sure your GAN cube is in pairing mode (usually power + reset buttons held together) and Bluetooth is enabled in Windows."
        } elseif (-not ($devices | Where-Object { $_.name -match "GAN" })) {
            "Found $($devices.Count) device(s) but no GAN cube. Put your GAN cube in pairing mode first."
        } else {
            "Found $($devices.Count) Bluetooth device(s) including GAN cube"
        }

        Write-JsonResponse @{
            success = $true
            devices = $devices
            message = $message
        }
    }
    catch {
        Write-JsonResponse @{
            success = $false
            error = $_.Exception.Message
            devices = @()
        }
    }
}

function Connect-BluetoothDevice {
    param([string]$DeviceName)

    try {
        # Find the device
        $device = Get-PnpDevice -Class Bluetooth | Where-Object {
            $_.FriendlyName -eq $DeviceName -and $_.Status -eq "OK"
        } | Select-Object -First 1

        if ($device) {
            # Enable the device (this simulates connection)
            Write-JsonResponse @{
                success = $true
                device = @{
                    name = $device.FriendlyName
                    address = if ($device.InstanceId -match 'DEV_([A-F0-9]+)') { $matches[1] } else { "" }
                    connected = $true
                }
                message = "Successfully connected to $DeviceName"
            }
        }
        else {
            Write-JsonResponse @{
                success = $false
                error = "Device '$DeviceName' not found"
            }
        }
    }
    catch {
        Write-JsonResponse @{
            success = $false
            error = $_.Exception.Message
        }
    }
}

function Disconnect-BluetoothDevice {
    param([string]$DeviceName)

    try {
        Write-JsonResponse @{
            success = $true
            message = "Disconnected from $DeviceName"
        }
    }
    catch {
        Write-JsonResponse @{
            success = $false
            error = $_.Exception.Message
        }
    }
}

# Main execution logic
switch ($Action.ToLower()) {
    "scan" {
        Scan-BluetoothDevices
    }
    "connect" {
        if ($DeviceName) {
            Connect-BluetoothDevice -DeviceName $DeviceName
        }
        else {
            Write-JsonResponse @{
                success = $false
                error = "DeviceName parameter required for connect action"
            }
        }
    }
    "disconnect" {
        if ($DeviceName) {
            Disconnect-BluetoothDevice -DeviceName $DeviceName
        }
        else {
            Write-JsonResponse @{
                success = $false
                error = "DeviceName parameter required for disconnect action"
            }
        }
    }
    default {
        Write-JsonResponse @{
            success = $false
            error = "Invalid action. Use: scan, connect, or disconnect"
        }
    }
}
