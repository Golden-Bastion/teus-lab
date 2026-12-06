package com.rightward.teuslab;

import android.os.Bundle;
import android.util.Log;

import com.google.androidgamesdk.GameActivity;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStream;

public final class MainActivity extends GameActivity {
    private static final String TAG = "TeusLab";
    private static final String APP_DIRECTORY_NAME = "TEUS Lab";

    static {
        System.loadLibrary("teus_lab");
    }

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        prepareBundledAssets();
        super.onCreate(savedInstanceState);
    }

    public String getNativeGameRootPath() {
        return new File(getFilesDir(), APP_DIRECTORY_NAME).getAbsolutePath();
    }

    public String getNativeDeviceLabel() {
        String manufacturer = android.os.Build.MANUFACTURER;
        String model = android.os.Build.MODEL;
        return manufacturer.equalsIgnoreCase(model) ? model : manufacturer + " " + model;
    }

    private void prepareBundledAssets() {
        File root = new File(getFilesDir(), APP_DIRECTORY_NAME);
        File bundledAssets = new File(new File(root, "bundled"), "assets");
        if (!bundledAssets.isDirectory() && !bundledAssets.mkdirs()) {
            Log.w(TAG, "Could not create bundled asset directory " + bundledAssets);
            return;
        }
        try {
            copyAssetDirectory("assets", bundledAssets);
        } catch (IOException exception) {
            Log.e(TAG, "Could not prepare prototype assets", exception);
        }
    }

    private void copyAssetDirectory(String assetPath, File destination) throws IOException {
        String[] children = getAssets().list(assetPath);
        if (children == null || children.length == 0) {
            return;
        }
        if (!destination.exists() && !destination.mkdirs()) {
            throw new IOException("Could not create " + destination);
        }
        for (String child : children) {
            String childPath = assetPath + "/" + child;
            File target = new File(destination, child);
            String[] nested = getAssets().list(childPath);
            if (nested != null && nested.length > 0) {
                copyAssetDirectory(childPath, target);
            } else {
                copyAssetFile(childPath, target);
            }
        }
    }

    private void copyAssetFile(String assetPath, File destination) throws IOException {
        File parent = destination.getParentFile();
        if (parent != null && !parent.isDirectory() && !parent.mkdirs()) {
            throw new IOException("Could not create " + parent);
        }
        try (InputStream input = getAssets().open(assetPath);
             FileOutputStream output = new FileOutputStream(destination)) {
            byte[] buffer = new byte[8192];
            int length;
            while ((length = input.read(buffer)) != -1) {
                output.write(buffer, 0, length);
            }
            output.getFD().sync();
        }
    }
}
