$ErrorActionPreference = 'Stop'
$network = 'Unknown'
$firewall = 'Unknown'
try {
    $address = Get-NetIPAddress -IPAddress $env:OJ_FIREWALL_ADDR | Select-Object -First 1
    if ($null -ne $address) {
        $connection = Get-NetConnectionProfile -InterfaceIndex $address.InterfaceIndex
        $network = [string]$connection.NetworkCategory
    }
} catch {}

try {
    $profile = switch ($network) {
        'DomainAuthenticated' { 'Domain' }
        'Private' { 'Private' }
        'Public' { 'Public' }
    }
    if ($profile) {
        $policy = Get-NetFirewallProfile -PolicyStore ActiveStore -Name $profile
        if ($policy.Enabled -eq 'False' -or $policy.DefaultInboundAction -eq 'Allow') {
            $firewall = 'NotRestrictedByDefault'
        } elseif ($policy.AllowInboundRules -eq 'False') {
            $firewall = 'InboundRulesDisabled'
        } else {
            $firewall = 'NoAppRule'
            $port = [int]$env:OJ_FIREWALL_PORT
            $rules = Get-NetFirewallApplicationFilter -PolicyStore ActiveStore |
                Where-Object { [Environment]::ExpandEnvironmentVariables($_.Program) -ieq $env:OJ_FIREWALL_EXE } |
                Get-NetFirewallRule |
                Where-Object {
                    $_.Enabled -eq 'True' -and $_.Direction -eq 'Inbound' -and $_.Action -eq 'Allow' -and
                    ($_.Profile -eq 'Any' -or ([string]$_.Profile -split ',\s*') -contains $profile)
                }
            foreach ($rule in $rules) {
                $filter = $rule | Get-NetFirewallPortFilter
                if ($filter.Protocol -notin @('Any', 'TCP', '6')) { continue }
                foreach ($local in $filter.LocalPort) {
                    if ($local -eq 'Any' -or $local -eq "$port" -or
                        ($local -match '^(\d+)-(\d+)$' -and $port -ge [int]$Matches[1] -and $port -le [int]$Matches[2])) {
                        $firewall = 'AppRuleFound'
                        break
                    }
                }
                if ($firewall -eq 'AppRuleFound') { break }
            }
        }
    }
} catch {
    $firewall = 'Unknown'
}
@{ network = $network; firewall = $firewall } | ConvertTo-Json -Compress
