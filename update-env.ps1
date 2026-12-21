$envVars = @(
    @{envVar = @{key = "DATABASE_URL"; value = "postgresql://college_lms:password@dpg-dcj7bd0u01pc73bg17i0-a.oregon-postgres.render.com/college_lms"}}
    @{envVar = @{key = "REDIS_URL"; value = "redis://red-dcj7bf6q1p3s73fgdif0.oregon-redis.render.com:6379"}}
    @{envVar = @{key = "JWT_SECRET"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "NEXTAUTH_SECRET"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "SMTP_HOST"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "SMTP_USER"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "SMTP_PASS"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "SMTP_FROM_EMAIL"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "S3_ENDPOINT"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "S3_ACCESS_KEY"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "S3_SECRET_KEY"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "SMS_API_KEY"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "SMS_API_SECRET"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
    @{envVar = @{key = "SMS_FROM_NUMBER"; value = "CHANGE_ME_IN_RENDER_DASHBOARD"}}
)

$headers = @{
    "Authorization" = "Bearer rnd_T7F0Pm9XuJzVf5OIrYuJI0vZgwHq"
    "Content-Type" = "application/json"
}

$serviceIds = @(
    "srv-dcj7cdou01pc73bg41lg",  # lms-api
    "srv-dcj7cguc6qcc73ai4ok0",  # lms-web
    "srv-dcj7ct6k1f9s73ab4tvg"   # lms-worker
)

foreach ($serviceId in $serviceIds) {
    Write-Host "Updating env vars for $serviceId..."
    foreach ($envVarWrapper in $envVars) {
        $envVar = $envVarWrapper.envVar
        Write-Host "  Setting $($envVar.key)..."
        try {
            $body = @{envVar = $envVar} | ConvertTo-Json -Depth 5 -Compress
            $response = Invoke-WebRequest -Headers @{
                "Authorization" = "Bearer rnd_T7F0Pm9XuJzVf5OIrYuJI0vZgwHq"
                "Content-Type" = "application/json"
            } -Uri "https://api.render.com/v1/services/$serviceId/env-vars" -Method POST -Body $body
            Write-Host "  $($envVar.key): $($response.StatusCode)"
        } catch {
            Write-Host "  $($envVar.key) Error: $($_.Exception.Message)"
            if ($_.Exception.Response) {
                $stream = $_.Exception.Response.GetResponseStream()
                $reader = New-Object System.IO.StreamReader($stream)
                $errorBody = $reader.ReadToEnd()
                Write-Host "  Error Body: $errorBody"
            }
        }
    }
}