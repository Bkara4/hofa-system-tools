<h1 align="center">Hofa System Tools - Hardware Monitoring and Drive Health for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-3fb950?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-8957e5?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2ea44f?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-8957e5?style=flat" alt="Version v1.0"></p>

<p align="center"><i>Hofa System Tools - hardware monitor, temperature alerts, drive health, system reports</i></p>

<p align="center"><img src="./assets/cover.png" alt="Hofa System Tools on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Windows 10/11 Download</h2>

<p align="center">
  <a href="https://bkara4.github.io/hofa-system-tools/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Hofa System Tools

Hofa System Tools is a Windows desktop utility from Hofa Software for monitoring hardware, reading temperatures, checking drive health, and generating reports. It runs in the system tray and raises alerts when sensors cross thresholds you define.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (64-bit) | Windows 11 23H2 or later |
| CPU | Dual-core 1.6 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU or network | DirectX 10 capable adapter | DirectX 12 capable adapter |
| Storage | 250 MB free space | 1 GB free space |
| Sensor access | Standard user account | Administrator rights for S.M.A.R.T. and fan sensors |

## Recipes

### Recipe 1: Pin live CPU and GPU temperatures to the taskbar

Keep core thermals visible without opening the full dashboard.

1. Open Hofa System Tools and click **Sensors** in the left pane.
2. Tick **CPU Package** and **GPU Core** under the Temperature group.
3. Click **Pin to Tray** and choose **Compact Readout**.
4. Right-click the tray readout and select **Refresh Interval > 2 s**.

**Gotcha:** Temperatures stay blank until the sensor driver finishes loading, which can take 10 to 15 seconds after login.

### Recipe 2: Set a temperature alert that fires before throttling

Get warned at a safe margin rather than at the thermal limit.

1. Go to **Alerts > New Rule** and pick **Temperature**.
2. Select **CPU Package**, set the threshold to 85 C, and duration to 30 seconds.
3. Choose **Desktop Notification** and enable **Play Sound**.
4. Click **Test Rule**, then **Save**.

**Gotcha:** A duration under 10 seconds triggers on short benchmark spikes and produces constant noise.

### Recipe 3: Run a S.M.A.R.T. scan on a failing drive

Check reallocated sectors and pending failures on a suspect disk.

1. Open **Storage > Drive Health** and select the drive letter.
2. Click **Run S.M.A.R.T. Scan** and wait for the attribute list to fill.
3. Expand **Reallocated Sectors** and **Pending Sectors** to read raw values.
4. Click **Export** and save the result as a CSV for your records.

**Gotcha:** USB enclosures often block S.M.A.R.T. passthrough, so the scan returns no attributes on external drives.

### Recipe 4: Schedule a weekly hardware report as PDF

Produce a dated snapshot of temperatures, voltages, and drive status.

1. Open **Reports > Scheduled** and click **Add Schedule**.
2. Set frequency to **Weekly**, pick a day and time, and choose **PDF** as the format.
3. Select the sections to include: **Sensors**, **Drive Health**, **Memory**.
4. Set the output folder and click **Enable**.

**Gotcha:** The task only runs while Hofa System Tools is running, so enable **Start with Windows** first.

### Recipe 5: Log sensor history to find intermittent overheating

Capture a long trace to catch spikes that happen while you are away.

1. Go to **Sensors > Logging** and click **Start Recording**.
2. Set sample rate to 5 seconds and pick the CSV output path.
3. Leave the machine running the workload that causes the problem.
4. Click **Stop Recording** and open the CSV in a spreadsheet to chart the columns.

**Gotcha:** Sampling every second for multi-hour sessions creates very large files, so keep the interval at 5 seconds or higher.
​
### Recipe 6: Export a sensor profile to another machine

Copy your thresholds and pinned sensors to a second PC.

1. Open **File > Export Profile** and save the `.hstprofile` file.
2. Copy the file to the target machine.
3. On that machine, open **File > Import Profile** and select the file.
4. Review the mapped sensors and click **Apply**.

**Gotcha:** Sensor names differ across motherboards, so rules for missing sensors import as disabled and need remapping.

## FAQ

### Does Hofa System Tools read fan speeds and voltages?
​
Yes. The Sensors pane lists fan RPM and voltage rails alongside temperatures when the motherboard exposes them, and those values can be pinned, logged, and alerted on like any other sensor.

### Which drive types support health monitoring?

SATA and NVMe drives report S.M.A.R.T. attributes directly. RAID arrays and many USB bridges do not pass the data through, so only basic capacity and status appear for those.

### Can alerts run a script or shut down the PC?

Alert rules can trigger desktop notifications, sounds, or a configurable shutdown action when a threshold holds for the set duration. Script launching is available under **Alerts > Actions**.

### Where are logs and exported reports stored?

By default everything goes to `%USERPROFILE%\Documents\Hofa System Tools`. The path is configurable per schedule and per logging session.

## Notes

Hofa System Tools is a product of Hofa Software. Windows is a trademark of Microsoft Corporation. Sensor coverage depends on motherboard and drive firmware exposure, and readings should be treated as guidance rather than a substitute for manufacturer diagnostics.

<!-- m:5cb832f743 -->
