<#
.SYNOPSIS
  VIking Phase 0 probe: what this PC's GPU reports of the D3D12 features the
  runtime needs, and the PC settings that matter on a small laptop.

.DESCRIPTION
  Needs no Rust, no Windows SDK and no game files. It creates a D3D12 device on
  each hardware adapter (no window, nothing drawn), asks the same feature
  questions as the runtime's host-capability check (GimzzyLarp hostcaps.rs,
  VIking pipeline/host.rs), and writes a JSON report next to this script.

  Requires PowerShell 7 (pwsh). Run:  pwsh -File .\viking-probe.ps1
#>
[CmdletBinding()]
param(
    [string]$Out = (Join-Path $PSScriptRoot 'probe-result.json')
)
$ErrorActionPreference = 'Stop'

Add-Type -TypeDefinition @'
using System;
using System.Runtime.InteropServices;

public static class VikingProbe
{
    [DllImport("dxgi.dll")]  static extern int CreateDXGIFactory1(ref Guid riid, out IntPtr factory);
    [DllImport("d3d12.dll")] static extern int D3D12CreateDevice(IntPtr adapter, int minFeatureLevel, ref Guid riid, out IntPtr device);

    delegate uint ReleaseFn(IntPtr self);
    delegate int  QueryInterfaceFn(IntPtr self, ref Guid riid, out IntPtr obj);
    delegate int  EnumAdapters1Fn(IntPtr self, uint index, out IntPtr adapter);
    delegate int  GetDesc1Fn(IntPtr self, IntPtr desc);
    delegate int  QueryVideoMemoryInfoFn(IntPtr self, uint node, int group, IntPtr info);
    delegate int  CheckFeatureSupportFn(IntPtr self, int feature, IntPtr data, uint size);

    static T Slot<T>(IntPtr obj, int index) where T : class
    {
        IntPtr vtbl = Marshal.ReadIntPtr(obj);
        IntPtr fn = Marshal.ReadIntPtr(vtbl, index * IntPtr.Size);
        return Marshal.GetDelegateForFunctionPointer(fn, typeof(T)) as T;
    }
    static void Release(IntPtr obj) { if (obj != IntPtr.Zero) Slot<ReleaseFn>(obj, 2)(obj); }

    static Guid IID_IDXGIFactory1 = new Guid("770aae78-f26f-4dba-a829-253c83d1b387");
    static Guid IID_IDXGIAdapter3 = new Guid("645967a4-1392-4310-a798-8053ce3e93fd");
    static Guid IID_ID3D12Device  = new Guid("189819f1-1db6-4b57-be54-1821339b85f7");

    public class Adapter
    {
        public int Index; public string Name; public uint VendorId; public uint DeviceId;
        public ulong DedicatedVideoMB; public ulong SharedSystemMB; public bool Software;
        public ulong LocalBudgetMB; public ulong LocalUsageMB;
        public string DeviceError;
        public int HighestShaderModel;           // 0x66 = 6.6
        public int[] Options;                    // D3D12_OPTIONS (15 ints)
        public int[] Options1;                   // D3D12_OPTIONS1 (6 ints)
        public int[] Options3;                   // D3D12_OPTIONS3 (5 ints)
        public int[] Options5;                   // D3D12_OPTIONS5 (3 ints)
        public int[] Options7;                   // D3D12_OPTIONS7 (2 ints)
        public int[] Options16;                  // D3D12_OPTIONS16 (2 ints)
        public int MaxFeatureLevel;              // 0xc200 = 12_2
    }

    static int[] Ask(IntPtr dev, int feature, int ints)
    {
        var check = Slot<CheckFeatureSupportFn>(dev, 13);
        IntPtr buf = Marshal.AllocHGlobal(ints * 4);
        try
        {
            for (int i = 0; i < ints; i++) Marshal.WriteInt32(buf, i * 4, 0);
            int hr = check(dev, feature, buf, (uint)(ints * 4));
            if (hr < 0) return null;
            var r = new int[ints];
            for (int i = 0; i < ints; i++) r[i] = Marshal.ReadInt32(buf, i * 4);
            return r;
        }
        finally { Marshal.FreeHGlobal(buf); }
    }

    static int AskShaderModel(IntPtr dev)
    {
        var check = Slot<CheckFeatureSupportFn>(dev, 13);
        IntPtr buf = Marshal.AllocHGlobal(4);
        try
        {
            for (int sm = 0x69; sm >= 0x60; sm--)
            {
                Marshal.WriteInt32(buf, sm);
                if (check(dev, 7 /* SHADER_MODEL */, buf, 4) >= 0) return Marshal.ReadInt32(buf);
            }
            return 0;
        }
        finally { Marshal.FreeHGlobal(buf); }
    }

    static int AskFeatureLevel(IntPtr dev)
    {
        // D3D12_FEATURE_DATA_FEATURE_LEVELS: UINT count; const D3D_FEATURE_LEVEL*; D3D_FEATURE_LEVEL max
        int[] levels = { 0xb000, 0xb100, 0xc000, 0xc100, 0xc200 };
        IntPtr arr = Marshal.AllocHGlobal(levels.Length * 4);
        IntPtr buf = Marshal.AllocHGlobal(24);
        try
        {
            for (int i = 0; i < levels.Length; i++) Marshal.WriteInt32(arr, i * 4, levels[i]);
            Marshal.WriteInt32(buf, 0, levels.Length);
            Marshal.WriteIntPtr(buf, 8, arr);
            Marshal.WriteInt32(buf, 16, 0);
            var check = Slot<CheckFeatureSupportFn>(dev, 13);
            if (check(dev, 2 /* FEATURE_LEVELS */, buf, 24) < 0) return 0;
            return Marshal.ReadInt32(buf, 16);
        }
        finally { Marshal.FreeHGlobal(arr); Marshal.FreeHGlobal(buf); }
    }

    public static Adapter[] Run()
    {
        var list = new System.Collections.Generic.List<Adapter>();
        IntPtr factory;
        int hr = CreateDXGIFactory1(ref IID_IDXGIFactory1, out factory);
        if (hr < 0) throw new Exception("CreateDXGIFactory1 failed: 0x" + hr.ToString("X8"));
        try
        {
            var enumAdapters = Slot<EnumAdapters1Fn>(factory, 12);
            for (uint i = 0; ; i++)
            {
                IntPtr adapter;
                if (enumAdapters(factory, i, out adapter) < 0) break; // DXGI_ERROR_NOT_FOUND
                try
                {
                    var a = new Adapter { Index = (int)i };
                    IntPtr desc = Marshal.AllocHGlobal(320);
                    try
                    {
                        Slot<GetDesc1Fn>(adapter, 10)(adapter, desc);
                        a.Name = Marshal.PtrToStringUni(desc);
                        a.VendorId = (uint)Marshal.ReadInt32(desc, 256);
                        a.DeviceId = (uint)Marshal.ReadInt32(desc, 260);
                        a.DedicatedVideoMB = (ulong)Marshal.ReadInt64(desc, 272) >> 20;
                        a.SharedSystemMB = (ulong)Marshal.ReadInt64(desc, 288) >> 20;
                        a.Software = (Marshal.ReadInt32(desc, 304) & 2) != 0; // DXGI_ADAPTER_FLAG_SOFTWARE
                    }
                    finally { Marshal.FreeHGlobal(desc); }

                    IntPtr a3;
                    if (Slot<QueryInterfaceFn>(adapter, 0)(adapter, ref IID_IDXGIAdapter3, out a3) >= 0)
                    {
                        IntPtr info = Marshal.AllocHGlobal(32);
                        try
                        {
                            if (Slot<QueryVideoMemoryInfoFn>(a3, 14)(a3, 0, 0 /* LOCAL */, info) >= 0)
                            {
                                a.LocalBudgetMB = (ulong)Marshal.ReadInt64(info, 0) >> 20;
                                a.LocalUsageMB = (ulong)Marshal.ReadInt64(info, 8) >> 20;
                            }
                        }
                        finally { Marshal.FreeHGlobal(info); Release(a3); }
                    }

                    if (!a.Software)
                    {
                        IntPtr dev;
                        hr = D3D12CreateDevice(adapter, 0xb000, ref IID_ID3D12Device, out dev);
                        if (hr < 0) a.DeviceError = "D3D12CreateDevice failed: 0x" + hr.ToString("X8");
                        else
                        {
                            try
                            {
                                a.MaxFeatureLevel = AskFeatureLevel(dev);
                                a.HighestShaderModel = AskShaderModel(dev);
                                a.Options   = Ask(dev, 0,  15);
                                a.Options1  = Ask(dev, 8,  6);
                                a.Options3  = Ask(dev, 21, 5);
                                a.Options5  = Ask(dev, 27, 3);
                                a.Options7  = Ask(dev, 32, 2);
                                a.Options16 = Ask(dev, 45, 2);
                            }
                            finally { Release(dev); }
                        }
                    }
                    list.Add(a);
                }
                finally { Release(adapter); }
            }
        }
        finally { Release(factory); }
        return list.ToArray();
    }
}
'@

function Format-Level([int]$fl) { if ($fl) { '{0}_{1}' -f ($fl -shr 12), (($fl -shr 8) -band 0xf) } else { '?' } }
function Format-SM([int]$sm) { if ($sm) { '{0}.{1}' -f ($sm -shr 4), ($sm -band 0xf) } else { '?' } }
function Format-Tier([int]$t) { if ($t -eq 0) { 'none' } else { '{0}.{1}' -f [math]::Floor($t / 10), ($t % 10) } }

$adapters = [VikingProbe]::Run()
$gpus = @()
foreach ($a in $adapters) {
    if ($a.Software) { continue }
    $o = $a.Options; $o1 = $a.Options1; $o3 = $a.Options3; $o5 = $a.Options5; $o7 = $a.Options7; $o16 = $a.Options16
    $g = [ordered]@{
        index                  = $a.Index
        name                   = $a.Name
        vendor                 = switch ($a.VendorId) { 0x10DE { 'NVIDIA' } 0x1002 { 'AMD' } 0x8086 { 'Intel' } default { '0x{0:X4}' -f $a.VendorId } }
        dedicated_vram_mb      = $a.DedicatedVideoMB
        wddm_budget_mb         = $a.LocalBudgetMB
        wddm_usage_now_mb      = $a.LocalUsageMB
        device_error           = $a.DeviceError
        feature_level          = Format-Level $a.MaxFeatureLevel
        shader_model           = Format-SM $a.HighestShaderModel
        resource_binding_tier  = if ($o) { $o[4] } else { $null }
        resource_heap_tier     = if ($o) { $o[14] } else { $null }
        stencil_ref            = if ($o) { [bool]$o[5] } else { $null }
        typed_uav_loads        = if ($o) { [bool]$o[6] } else { $null }
        wave_ops               = if ($o1) { [bool]$o1[0] } else { $null }
        wave_lanes             = if ($o1) { '{0}-{1}' -f $o1[1], $o1[2] } else { $null }
        int64_shader_ops       = if ($o1) { [bool]$o1[5] } else { $null }
        barycentrics           = if ($o3) { [bool]$o3[4] } else { $null }
        raytracing_tier        = if ($o5) { Format-Tier $o5[2] } else { $null }
        mesh_shader_tier       = if ($o7) { Format-Tier $o7[0] } else { $null }
        sampler_feedback_tier  = if ($o7) { switch ($o7[1]) { 0 { 'none' } 90 { '0.9' } 100 { '1.0' } default { $o7[1] } } } else { $null }
        gpu_upload_heaps       = if ($o16) { [bool]$o16[1] } else { $null }
    }

    # What the VODKA 0.8.1 runtime does with each answer (crates/larp-gpu: pipeline/host.rs, rt.rs, hostcaps).
    $blockers = @(); $degraded = @()
    if ($a.DeviceError) { $blockers += "no D3D12 device: $($a.DeviceError)" }
    else {
        if ($a.HighestShaderModel -lt 0x66) { $blockers += "shader model $($g.shader_model) < 6.6: translated shaders cannot run" }
        if (-not $o7 -or $o7[0] -eq 0) { $blockers += 'no mesh shaders: every mesh draw is dropped, most of the world is not drawn (no fallback exists)' }
        if (-not $o -or $o[4] -lt 3) { $blockers += 'resource binding tier < 3: no direct descriptor indexing' }
        if (-not $o1 -or -not $o1[0] -or $o1[1] -gt 32 -or $o1[2] -lt 32) { $blockers += 'no 32-lane waves' }
        if (-not $o5 -or $o5[2] -lt 11) { $degraded += 'ray tracing tier < 1.1: host ray tracing off; needs the No-RT lighting path (AMER larp-legacy)' }
        if ($o3 -and -not $o3[4]) { $degraded += 'no barycentrics: pixel programs that read them are not run' }
        if ($o -and -not $o[5]) { $degraded += "no stencil reference output: programs that write it are not run" }
        if ($o16 -and -not $o16[1]) { $degraded += 'no GPU upload heaps (Resizable BAR): scratch memory read over PCIe' }
        if ($a.VendorId -eq 0x10DE) { $degraded += 'no tensor cores on GTX 16 / older: DLSS unavailable, use FSR 3 or XeSS' * [int]($a.Name -match 'GTX') }
        if ($a.LocalBudgetMB -gt 0 -and $a.LocalBudgetMB -lt 7000) { $degraded += "WDDM budget $($a.LocalBudgetMB) MB: far under the ~5.6 GB VIking's VRAM model gives the Series S profile" }
    }
    $g.blockers = $blockers
    $g.degraded = @($degraded | Where-Object { $_ })
    $g.verdict = if ($blockers.Count) { 'NO-GO' } else { 'GO' }
    $gpus += [pscustomobject]$g
}

# PC settings the reference launchers check (VIking "PC recommendations", AMER, DarlingLucia).
$os  = Get-CimInstance Win32_OperatingSystem
$cpu = Get-CimInstance Win32_Processor | Select-Object -First 1
$pf  = Get-CimInstance Win32_PageFileUsage -ErrorAction SilentlyContinue
$pfAuto = (Get-CimInstance Win32_ComputerSystem).AutomaticManagedPagefile
$hags = (Get-ItemProperty 'HKLM:\SYSTEM\CurrentControlSet\Control\GraphicsDrivers' -Name HwSchMode -ErrorAction SilentlyContinue).HwSchMode
$avx2 = $false
try {
    Add-Type -TypeDefinition 'public static class VkCpu { [System.Runtime.InteropServices.DllImport("kernel32.dll")] public static extern bool IsProcessorFeaturePresent(uint f); }'
    $avx2 = [VkCpu]::IsProcessorFeaturePresent(40) # PF_AVX2_INSTRUCTIONS_AVAILABLE
} catch { }

$pc = [ordered]@{
    os                    = "$($os.Caption) $($os.Version)"
    cpu                   = $cpu.Name.Trim()
    cores_threads         = "$($cpu.NumberOfCores)/$($cpu.NumberOfLogicalProcessors)"
    avx2                  = $avx2
    ram_gb                = [math]::Round($os.TotalVisibleMemorySize / 1MB, 1)
    pagefile_mb           = ($pf | Measure-Object AllocatedBaseSize -Sum).Sum
    pagefile_system_managed = $pfAuto
    hags                  = switch ($hags) { 2 { 'on' } 1 { 'off' } default { 'not set (Windows default)' } }
    adapter0_is_dgpu      = ($gpus | Select-Object -First 1).vendor -eq 'NVIDIA'
}
$notes = @()
if (-not $pc.pagefile_system_managed -and -not $pc.pagefile_mb) { $notes += 'NO PAGE FILE: the commit limit is physical RAM only; shader compilation and play will run out of commit. References recommend 24-32 GB on 16 GB PCs' }
elseif ($pc.ram_gb -le 16 -and -not $pc.pagefile_system_managed -and $pc.pagefile_mb -lt 24000) { $notes += 'page file under 24 GB on a 16 GB PC: references recommend 24-32 GB' }
if ($pc.hags -eq 'off') { $notes += 'hardware-accelerated GPU scheduling is off' }
if (-not $pc.adapter0_is_dgpu -and ($gpus | Where-Object vendor -eq 'NVIDIA')) { $notes += 'the NVIDIA GPU is not adapter 0 (Optimus): the runtime must be set to the high-performance GPU in Windows Graphics settings' }
if (-not $avx2) { $notes += 'no AVX2: the x86-64-v3 release builds will not run' }
$pc.notes = $notes

$report = [ordered]@{ probe = 'viking-probe 0.1'; date = (Get-Date).ToString('s'); pc = $pc; gpus = $gpus }
$report | ConvertTo-Json -Depth 5 | Set-Content -Encoding utf8 $Out

foreach ($g in $gpus) {
    Write-Host ""
    Write-Host ("[{0}] {1} ({2})  ->  {3}" -f $g.index, $g.name, $g.vendor, $g.verdict)
    $g.PSObject.Properties | Where-Object { $_.Name -notin 'index','name','vendor','blockers','degraded','verdict' } |
        ForEach-Object { Write-Host ("    {0,-22} {1}" -f $_.Name, $_.Value) }
    foreach ($b in $g.blockers) { Write-Host "    BLOCKER: $b" }
    foreach ($d in $g.degraded) { Write-Host "    degraded: $d" }
}
Write-Host ""
$pc.GetEnumerator() | Where-Object Key -ne 'notes' | ForEach-Object { Write-Host ("PC  {0,-24} {1}" -f $_.Key, $_.Value) }
foreach ($n in $notes) { Write-Host "PC  note: $n" }
Write-Host "`nReport: $Out"
