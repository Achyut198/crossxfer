package com.crossxfer.app;

import android.app.Activity;
import android.app.AlertDialog;
import android.app.DownloadManager;
import android.content.Context;
import android.content.Intent;
import android.content.SharedPreferences;
import android.graphics.Color;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.os.Environment;
import android.os.Handler;
import android.os.Looper;
import android.text.InputType;
import android.util.TypedValue;
import android.view.Gravity;
import android.view.ViewGroup;
import android.webkit.DownloadListener;
import android.webkit.URLUtil;
import android.webkit.ValueCallback;
import android.webkit.WebChromeClient;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.Button;
import android.widget.EditText;
import android.widget.LinearLayout;
import android.widget.TextView;
import android.widget.Toast;

import java.io.File;
import java.net.InetSocketAddress;
import java.net.Socket;

public class MainActivity extends Activity {
    private static final int FILE_CHOOSER_REQ = 1001;
    private static final int LOCAL_PORT = 47830;
    private static final String PREFS = "crossxfer_prefs";
    private static final String KEY_LAST_MAC = "last_mac_url";

    private WebView webView;
    private Process engineProcess;
    private ValueCallback<Uri[]> filePathCallback;
    private final Handler handler = new Handler(Looper.getMainLooper());
    private String sharedDirPath;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);

        LinearLayout root = new LinearLayout(this);
        root.setOrientation(LinearLayout.VERTICAL);
        root.setBackgroundColor(Color.parseColor("#090D16"));

        LinearLayout bar = new LinearLayout(this);
        bar.setOrientation(LinearLayout.HORIZONTAL);
        bar.setGravity(Gravity.CENTER_VERTICAL);
        int pad = dp(10);
        bar.setPadding(pad, pad, pad, pad);
        bar.setBackgroundColor(Color.parseColor("#121826"));

        TextView title = new TextView(this);
        title.setText("⇄ CrossXfer");
        title.setTextColor(Color.parseColor("#EDF2FF"));
        title.setTextSize(TypedValue.COMPLEX_UNIT_SP, 15);
        LinearLayout.LayoutParams titleLp = new LinearLayout.LayoutParams(
                0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f);
        bar.addView(title, titleLp);

        Button localBtn = makeBtn("This Phone", "#26324A");
        localBtn.setOnClickListener(v -> loadUrl("http://127.0.0.1:" + LOCAL_PORT + "/"));
        bar.addView(localBtn);

        LinearLayout.LayoutParams gapLp = new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT);
        gapLp.setMargins(dp(8), 0, 0, 0);
        Button macBtn = makeBtn("Connect Mac", "#3B82F6");
        macBtn.setOnClickListener(v -> showConnectMacDialog());
        bar.addView(macBtn, gapLp);

        root.addView(bar, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.WRAP_CONTENT));

        webView = new WebView(this);
        webView.setBackgroundColor(Color.parseColor("#090D16"));
        configureWebView();
        root.addView(webView, new LinearLayout.LayoutParams(
                ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f));

        setContentView(root);
        sharedDirPath = pickSharedDir();
        startEngineAndLoad();
    }

    private Button makeBtn(String label, String hexBg) {
        Button b = new Button(this);
        b.setText(label);
        b.setAllCaps(false);
        b.setTextColor(Color.WHITE);
        b.setTextSize(TypedValue.COMPLEX_UNIT_SP, 12);
        b.setBackgroundColor(Color.parseColor(hexBg));
        b.setPadding(dp(12), dp(6), dp(12), dp(6));
        return b;
    }

    private int dp(int v) {
        return Math.round(TypedValue.applyDimension(
                TypedValue.COMPLEX_UNIT_DIP, v, getResources().getDisplayMetrics()));
    }

    private String pickSharedDir() {
        File ext = getExternalFilesDir(Environment.DIRECTORY_DOWNLOADS);
        if (ext == null) {
            ext = getFilesDir();
        }
        File dir = new File(ext, "CrossXfer");
        if (!dir.exists()) {
            //noinspection ResultOfMethodCallIgnored
            dir.mkdirs();
        }
        return dir.getAbsolutePath();
    }

    private void configureWebView() {
        WebSettings ws = webView.getSettings();
        ws.setJavaScriptEnabled(true);
        ws.setDomStorageEnabled(true);
        ws.setAllowFileAccess(true);
        ws.setLoadWithOverviewMode(true);
        ws.setUseWideViewPort(true);
        ws.setMixedContentMode(WebSettings.MIXED_CONTENT_ALWAYS_ALLOW);

        webView.setWebViewClient(new WebViewClient() {
            @Override
            public boolean shouldOverrideUrlLoading(WebView view, String url) {
                view.loadUrl(url);
                return true;
            }
        });

        webView.setWebChromeClient(new WebChromeClient() {
            @Override
            public boolean onShowFileChooser(WebView wv, ValueCallback<Uri[]> cb,
                                             FileChooserParams params) {
                if (filePathCallback != null) {
                    filePathCallback.onReceiveValue(null);
                }
                filePathCallback = cb;
                Intent intent = new Intent(Intent.ACTION_GET_CONTENT);
                intent.addCategory(Intent.CATEGORY_OPENABLE);
                intent.setType("*/*");
                intent.putExtra(Intent.EXTRA_ALLOW_MULTIPLE, true);
                try {
                    startActivityForResult(Intent.createChooser(intent, "Select files to send"), FILE_CHOOSER_REQ);
                } catch (Exception e) {
                    filePathCallback = null;
                    toast("No file picker available");
                    return false;
                }
                return true;
            }
        });

        webView.setDownloadListener(new DownloadListener() {
            @Override
            public void onDownloadStart(String url, String ua, String cd, String mime, long len) {
                try {
                    String name = URLUtil.guessFileName(url, cd, mime);
                    DownloadManager.Request req = new DownloadManager.Request(Uri.parse(url));
                    req.setTitle(name);
                    req.setNotificationVisibility(DownloadManager.Request.VISIBILITY_VISIBLE_NOTIFY_COMPLETED);
                    req.setDestinationInExternalPublicDir(Environment.DIRECTORY_DOWNLOADS, "CrossXfer/" + name);
                    DownloadManager dm = (DownloadManager) getSystemService(Context.DOWNLOAD_SERVICE);
                    if (dm != null) {
                        dm.enqueue(req);
                        toast("Downloading " + name + " to Downloads/CrossXfer");
                    }
                } catch (Exception e) {
                    toast("Download error: " + e.getMessage());
                }
            }
        });
    }

    private void startEngineAndLoad() {
        new Thread(() -> {
            if (!isPortOpen(LOCAL_PORT)) {
                String binPath = getApplicationInfo().nativeLibraryDir + "/libcrossxfer.so";
                File bin = new File(binPath);
                if (!bin.exists()) {
                    handler.post(() -> toast("Bundled Rust engine missing: " + binPath));
                    return;
                }
                try {
                    ProcessBuilder pb = new ProcessBuilder(
                            binPath,
                            "serve",
                            "--port", String.valueOf(LOCAL_PORT),
                            "--dir", sharedDirPath
                    );
                    pb.environment().put("HOME", getFilesDir().getAbsolutePath());
                    pb.environment().put("HOSTNAME", Build.MODEL != null ? Build.MODEL : "Android");
                    pb.redirectErrorStream(true);
                    engineProcess = pb.start();
                } catch (Exception e) {
                    handler.post(() -> toast("Engine launch failed: " + e.getMessage()));
                    return;
                }
                for (int i = 0; i < 40; i++) {
                    if (isPortOpen(LOCAL_PORT)) break;
                    try {
                        Thread.sleep(100);
                    } catch (InterruptedException ignored) {
                        break;
                    }
                }
            }
            handler.post(() -> loadUrl("http://127.0.0.1:" + LOCAL_PORT + "/"));
        }).start();
    }

    private boolean isPortOpen(int port) {
        try (Socket s = new Socket()) {
            s.connect(new InetSocketAddress("127.0.0.1", port), 150);
            return true;
        } catch (Exception e) {
            return false;
        }
    }

    private void showConnectMacDialog() {
        SharedPreferences prefs = getSharedPreferences(PREFS, MODE_PRIVATE);
        String last = prefs.getString(KEY_LAST_MAC, "http://192.168.2.1:47830");

        LinearLayout box = new LinearLayout(this);
        box.setOrientation(LinearLayout.VERTICAL);
        box.setPadding(dp(18), dp(12), dp(18), dp(4));

        EditText urlInput = new EditText(this);
        urlInput.setHint("http://192.168.x.x:47830");
        urlInput.setText(last);
        urlInput.setInputType(InputType.TYPE_TEXT_VARIATION_URI);
        box.addView(urlInput);

        EditText pinInput = new EditText(this);
        pinInput.setHint("6-digit PIN (optional)");
        pinInput.setInputType(InputType.TYPE_CLASS_NUMBER);
        box.addView(pinInput);

        new AlertDialog.Builder(this)
                .setTitle("Connect to MacBook / PC")
                .setMessage("Enter the URL shown on CrossXfer (or scan its QR code with your camera).")
                .setView(box)
                .setPositiveButton("Connect", (d, w) -> {
                    String rawUrl = urlInput.getText().toString().trim();
                    if (!rawUrl.startsWith("http://") && !rawUrl.startsWith("https://")) {
                        rawUrl = "http://" + rawUrl;
                    }
                    while (rawUrl.endsWith("/")) {
                        rawUrl = rawUrl.substring(0, rawUrl.length() - 1);
                    }
                    prefs.edit().putString(KEY_LAST_MAC, rawUrl).apply();
                    String pin = pinInput.getText().toString().trim();
                    String finalUrl = pin.isEmpty() ? rawUrl + "/" : rawUrl + "/?token=" + Uri.encode(pin);
                    loadUrl(finalUrl);
                })
                .setNegativeButton("Cancel", null)
                .show();
    }

    private void loadUrl(String url) {
        if (webView != null) {
            webView.loadUrl(url);
        }
    }

    private void toast(String msg) {
        Toast.makeText(this, msg, Toast.LENGTH_SHORT).show();
    }

    @Override
    protected void onActivityResult(int req, int res, Intent data) {
        super.onActivityResult(req, res, data);
        if (req == FILE_CHOOSER_REQ && filePathCallback != null) {
            Uri[] results = null;
            if (res == RESULT_OK && data != null) {
                if (data.getClipData() != null) {
                    int n = data.getClipData().getItemCount();
                    results = new Uri[n];
                    for (int i = 0; i < n; i++) {
                        results[i] = data.getClipData().getItemAt(i).getUri();
                    }
                } else if (data.getData() != null) {
                    results = new Uri[]{data.getData()};
                }
            }
            filePathCallback.onReceiveValue(results);
            filePathCallback = null;
        }
    }

    @Override
    public void onBackPressed() {
        if (webView != null && webView.canGoBack()) {
            webView.goBack();
        } else {
            super.onBackPressed();
        }
    }

    @Override
    protected void onDestroy() {
        if (engineProcess != null) {
            engineProcess.destroy();
            engineProcess = null;
        }
        super.onDestroy();
    }
}
