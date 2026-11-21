# Copyright (c) 2025-2026 Jay Hu; MIT, see licenses/diddoe-MIT.txt.
# Source faef00b934ee993be707b40f0cf0021420deedcc, custom_cnn_v2/custom_cnn_v2.ipynb; extracted without executing notebook.
import torch
from torch import nn

class SqueezeExcitation(nn.Module):
    """Channel attention mechanism for adaptive feature recalibration."""

    def __init__(self, channels, reduction=16):
        """Build the layers."""
        super().__init__()
        self.avg_pool = nn.AdaptiveAvgPool2d(1)
        self.fc = nn.Sequential(nn.Linear(channels, channels // reduction, bias=False), nn.GELU(), nn.Linear(channels // reduction, channels, bias=False), nn.Sigmoid())

    def forward(self, x):
        """Run the forward pass."""
        b, c, _, _ = x.size()
        y = self.avg_pool(x).view(b, c)
        y = self.fc(y).view(b, c, 1, 1)
        return x * y.expand_as(x)

class SkinLesionConvBlock(nn.Module):
    """Depthwise separable convolution with SE attention and dropout."""

    def __init__(self, in_channels, out_channels, kernel_size=3, stride=1, dropout=0.1):
        """Build the layers."""
        super().__init__()
        padding = kernel_size // 2
        self.depthwise = nn.Conv2d(in_channels, in_channels, kernel_size=kernel_size, stride=stride, padding=padding, groups=in_channels, bias=False)
        self.bn1 = nn.BatchNorm2d(in_channels)
        self.pointwise = nn.Conv2d(in_channels, out_channels, kernel_size=1, bias=False)
        self.bn2 = nn.BatchNorm2d(out_channels)
        self.activation = nn.GELU()
        self.se = SqueezeExcitation(out_channels)
        self.dropout = nn.Dropout2d(dropout)

    def forward(self, x):
        """Run the forward pass."""
        x = self.depthwise(x)
        x = self.bn1(x)
        x = self.activation(x)
        x = self.pointwise(x)
        x = self.bn2(x)
        x = self.activation(x)
        x = self.se(x)
        x = self.dropout(x)
        return x

class ResidualSkinBlock(nn.Module):
    """Residual block with skip connections for better gradient flow."""

    def __init__(self, in_channels, out_channels, dropout=0.1):
        """Build the layers."""
        super().__init__()
        self.conv1 = SkinLesionConvBlock(in_channels, out_channels, dropout=dropout)
        self.conv2 = SkinLesionConvBlock(out_channels, out_channels, dropout=dropout)
        self.skip = nn.Identity()
        if in_channels != out_channels:
            self.skip = nn.Sequential(nn.Conv2d(in_channels, out_channels, kernel_size=1, bias=False), nn.BatchNorm2d(out_channels))

    def forward(self, x):
        """Run the forward pass."""
        identity = self.skip(x)
        out = self.conv1(x)
        out = self.conv2(out)
        return out + identity

class MultiScaleFeatureBlock(nn.Module):
    """Parallel convolutions with 3x3, 5x5, 7x7 kernels for multi-scale features."""

    def __init__(self, in_channels, out_channels):
        """Build the layers."""
        super().__init__()
        branch_channels = out_channels // 3
        self.branch3x3 = nn.Sequential(nn.Conv2d(in_channels, branch_channels, kernel_size=3, padding=1, bias=False), nn.BatchNorm2d(branch_channels), nn.GELU())
        self.branch5x5 = nn.Sequential(nn.Conv2d(in_channels, branch_channels, kernel_size=5, padding=2, bias=False), nn.BatchNorm2d(branch_channels), nn.GELU())
        self.branch7x7 = nn.Sequential(nn.Conv2d(in_channels, branch_channels, kernel_size=7, padding=3, bias=False), nn.BatchNorm2d(branch_channels), nn.GELU())
        concat_channels = branch_channels * 3
        self.fusion = nn.Sequential(nn.Conv2d(concat_channels, out_channels, kernel_size=1, bias=False), nn.BatchNorm2d(out_channels), nn.GELU())

    def forward(self, x):
        """Run the forward pass."""
        b3 = self.branch3x3(x)
        b5 = self.branch5x5(x)
        b7 = self.branch7x7(x)
        concat = torch.cat([b3, b5, b7], dim=1)
        return self.fusion(concat)

class MultiHeadSelfAttention(nn.Module):
    """KAN-inspired multi-head self-attention over feature-map tokens."""

    def __init__(self, embed_dim, num_heads):
        """Build the layers."""
        super().__init__()
        assert embed_dim % num_heads == 0
        self.embed_dim = embed_dim
        self.num_heads = num_heads
        self.head_dim = embed_dim // num_heads
        self.qkv = nn.Linear(embed_dim, embed_dim * 3)
        self.out = nn.Linear(embed_dim, embed_dim)
        self.scale = self.head_dim ** (-0.5)

    def forward(self, x):
        """Run the forward pass."""
        B, N, C = x.shape
        qkv = self.qkv(x)
        qkv = qkv.reshape(B, N, 3, self.num_heads, self.head_dim)
        qkv = qkv.permute(2, 0, 3, 1, 4)
        q, k, v = (qkv[0], qkv[1], qkv[2])
        attn = q @ k.transpose(-2, -1) * self.scale
        attn = attn.softmax(dim=-1)
        out = attn @ v
        out = out.transpose(1, 2).reshape(B, N, C)
        return self.out(out)

class SkinLesionCNN(nn.Module):
    """Custom CNN for Skin Lesion Classification with 14 classes."""

    def __init__(self, num_classes=14):
        """Build the layers."""
        super().__init__()
        self.stem = nn.Sequential(nn.Conv2d(3, 64, kernel_size=3, stride=1, padding=1, bias=False), nn.BatchNorm2d(64), nn.GELU())
        self.stage1 = SkinLesionConvBlock(64, 64)
        self.pool1 = nn.MaxPool2d(2, 2)
        self.stage2 = ResidualSkinBlock(64, 128)
        self.pool2 = nn.MaxPool2d(2, 2)
        self.stage3 = MultiScaleFeatureBlock(128, 256)
        self.pool3 = nn.MaxPool2d(2, 2)
        self.stage4 = SkinLesionConvBlock(256, 512)
        self.gap = nn.AdaptiveAvgPool2d(1)
        self.attention = MultiHeadSelfAttention(512, num_heads=8)
        self.classifier = nn.Sequential(nn.Linear(512, 256), nn.GELU(), nn.Dropout(0.5), nn.Linear(256, num_classes))

    def forward(self, x):
        """Run the forward pass."""
        x = self.stem(x)
        x = self.stage1(x)
        x = self.pool1(x)
        x = self.stage2(x)
        x = self.pool2(x)
        x = self.stage3(x)
        x = self.pool3(x)
        x = self.stage4(x)
        B, C, H, W = x.shape
        x = x.view(B, C, -1).permute(0, 2, 1)
        x = self.attention(x)
        x = x.permute(0, 2, 1).view(B, C, H, W)
        x = self.gap(x)
        x = x.view(x.size(0), -1)
        x = self.classifier(x)
        return x
