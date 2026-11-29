<?php
declare(strict_types=1);

function respond(int $status, array $body): never
{
    http_response_code($status);
    header('Content-Type: application/json; charset=utf-8');
    echo json_encode($body, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
    exit;
}

$origin = $_SERVER['HTTP_ORIGIN'] ?? '';
if ($origin !== '') {
    $scheme = parse_url($origin, PHP_URL_SCHEME);
    $host = strtolower((string) parse_url($origin, PHP_URL_HOST));
    $allowed = $scheme === 'https'
        && ($host === 'paradigm-shift.seriousdesign.net'
            || $host === 'itch.io'
            || str_ends_with($host, '.itch.io')
            || $host === 'itch.zone'
            || str_ends_with($host, '.itch.zone'));
    if (!$allowed) {
        respond(403, ['ok' => false]);
    }
    header('Access-Control-Allow-Origin: ' . $origin);
    header('Vary: Origin');
}

if ($_SERVER['REQUEST_METHOD'] === 'OPTIONS') {
    header('Access-Control-Allow-Methods: POST, OPTIONS');
    header('Access-Control-Max-Age: 600');
    http_response_code(204);
    exit;
}

if ($_SERVER['REQUEST_METHOD'] !== 'POST') {
    header('Allow: POST, OPTIONS');
    respond(405, ['ok' => false]);
}

$raw = file_get_contents('php://input', false, null, 0, 10001);
if ($raw === false || strlen($raw) > 10000) {
    respond(413, ['ok' => false]);
}

$payload = json_decode($raw, true);
if (!is_array($payload)) {
    respond(400, ['ok' => false]);
}

$category = $payload['category'] ?? null;
$message = $payload['message'] ?? null;
$version = $payload['version'] ?? null;
$language = $payload['language'] ?? null;
$screen = $payload['screen'] ?? null;
$level = $payload['level'] ?? null;
$allowedScreens = ['playing', 'minigame', 'card', 'prompt', 'journal', 'game_over', 'route', 'intro', 'settings', 'title'];

if (!in_array($category, ['bug', 'suggestion'], true)
    || !is_string($message)
    || !is_string($version)
    || !preg_match('/^[0-9A-Za-z.+-]{1,40}$/', $version)
    || !in_array($language, ['EN', 'DE', 'ES'], true)
    || !in_array($screen, $allowedScreens, true)
    || !is_string($level)
    || !preg_match('/^[a-z0-9-]{1,80}$/', $level)) {
    respond(400, ['ok' => false]);
}

$message = str_replace(["\r\n", "\r"], "\n", trim($message));
$message = preg_replace('/[^\P{C}\n\t]/u', '', $message);
if (!is_string($message) || strlen($message) > 8000 || preg_match('//u', $message) !== 1) {
    respond(400, ['ok' => false]);
}
preg_match_all('/./us', $message, $characters);
if (count($characters[0]) < 8 || count($characters[0]) > 2000) {
    respond(400, ['ok' => false]);
}

$entry = [
    'received_at' => gmdate('c'),
    'category' => $category,
    'message' => $message,
    'game_version' => $version,
    'language' => $language,
    'screen' => $screen,
    'level' => $level,
];
$line = json_encode($entry, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
$path = dirname(__DIR__) . '/var/feedback/entries.ndjson';
$file = @fopen($path, 'ab');
if ($file === false) {
    respond(503, ['ok' => false]);
}

$record = $line . "\n";
$saved = flock($file, LOCK_EX);
if ($saved) {
    $start = ftell($file);
    $written = 0;
    while ($written < strlen($record)) {
        $chunk = fwrite($file, substr($record, $written));
        if ($chunk === false || $chunk === 0) {
            $saved = false;
            break;
        }
        $written += $chunk;
    }
    $saved = $saved && fflush($file);
    if (!$saved && $start !== false) {
        ftruncate($file, $start);
    }
    flock($file, LOCK_UN);
}
fclose($file);
if (!$saved) {
    respond(503, ['ok' => false]);
}

respond(201, ['ok' => true]);
