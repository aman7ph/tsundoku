import Feather from "@expo/vector-icons/Feather";
import Ionicons from "@expo/vector-icons/Ionicons";
import { useState, type ReactNode } from "react";
import {
  Image,
  Linking,
  Pressable,
  StyleSheet,
  Text,
  View,
  type ImageResizeMode,
  type ImageStyle,
  type StyleProp,
} from "react-native";

import type { Resource, ResourceChanges } from "@/api/resources";
import { colors } from "@/theme/colors";
import { fonts } from "@/theme/fonts";

export type LinkItem = {
  id: string;
  url: string;
  title: string | null;
  description: string | null;
  shareable: boolean;
  visited?: boolean;
  image_url?: string | null;
  icon_url?: string | null;
};

export type LinkToggleChanges = {
  visited?: boolean;
  shareable?: boolean;
};

type LinkCardProps = {
  resource: LinkItem;
  onToggle: (changes: LinkToggleChanges) => void;
  onMenuPress: () => void;
};

function siteOf(url: string): string {
  const match = url.match(/^https?:\/\/(?:www\.)?([^/?#:]+)/i);
  return match ? match[1] : url;
}

type RemoteImageProps = {
  uri: string | null;
  style: StyleProp<ImageStyle>;
  resizeMode: ImageResizeMode;
  fallback: ReactNode;
};

function RemoteImage({ uri, style, resizeMode, fallback }: RemoteImageProps) {
  const [failedUri, setFailedUri] = useState<string | null>(null);

  if (!uri || failedUri === uri) {
    return <>{fallback}</>;
  }

  return (
    <Image
      source={{ uri }}
      style={style}
      resizeMode={resizeMode}
      onError={() => setFailedUri(uri)}
    />
  );
}

function Thumb({ resource }: { resource: LinkItem }) {
  return (
    <View style={styles.thumb}>
      <RemoteImage
        uri={resource.image_url ?? null}
        style={styles.thumbImage}
        resizeMode="cover"
        fallback={
          <RemoteImage
            uri={resource.icon_url ?? null}
            style={styles.thumbIcon}
            resizeMode="contain"
            fallback={
              <Feather name="link" size={20} color={colors.mutedStrong} />
            }
          />
        }
      />
    </View>
  );
}

function SiteLine({ resource }: { resource: LinkItem }) {
  return (
    <View style={styles.siteLine}>
      <RemoteImage
        uri={resource.icon_url ?? null}
        style={styles.favicon}
        resizeMode="contain"
        fallback={<Feather name="globe" size={14} color={colors.mutedStrong} />}
      />
      <Text numberOfLines={1} style={[fonts.sans, styles.site]}>
        {siteOf(resource.url)}
      </Text>
    </View>
  );
}

export function LinkCard({ resource, onToggle, onMenuPress }: LinkCardProps) {
  const open = () => void Linking.openURL(resource.url).catch(() => undefined);

  return (
    <View style={[styles.card, resource.visited && styles.cardVisited]}>
      <View style={styles.top}>
        <Pressable
          accessibilityRole="link"
          onPress={open}
          style={styles.linkArea}
        >
          <Thumb resource={resource} />
          <View style={styles.text}>
            <Text numberOfLines={2} style={[fonts.sans, styles.title]}>
              {resource.title ?? siteOf(resource.url)}
            </Text>
            {resource.title ? <SiteLine resource={resource} /> : null}
          </View>
        </Pressable>

        <Pressable
          accessibilityRole="button"
          accessibilityLabel="More options"
          hitSlop={12}
          onPress={onMenuPress}
        >
          <Feather
            name="more-horizontal"
            size={20}
            color={colors.mutedStrong}
          />
        </Pressable>
      </View>

      {resource.description ? (
        <Text numberOfLines={2} style={[fonts.sans, styles.description]}>
          {resource.description}
        </Text>
      ) : null}

      <View style={styles.footer}>
        {resource.visited !== undefined ? (
          <Pressable
            accessibilityRole="checkbox"
            accessibilityState={{ checked: resource.visited }}
            onPress={() => onToggle({ visited: !resource.visited })}
            style={styles.visited}
          >
            <View style={[styles.check, resource.visited && styles.checkOn]}>
              {resource.visited ? (
                <Feather name="check" size={14} color={colors.paper} />
              ) : null}
            </View>
            <Text style={[fonts.sans, styles.visitedLabel]}>Visited</Text>
          </Pressable>
        ) : (
          <View />
        )}

        <Pressable
          accessibilityRole="checkbox"
          accessibilityLabel="Worth sharing"
          accessibilityState={{ checked: resource.shareable }}
          hitSlop={8}
          onPress={() => onToggle({ shareable: !resource.shareable })}
          style={styles.heart}
        >
          <Ionicons
            name={resource.shareable ? "heart" : "heart-outline"}
            size={20}
            color={resource.shareable ? colors.coral : colors.mutedStrong}
          />
        </Pressable>
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  card: {
    gap: 8,
    overflow: "hidden",
    backgroundColor: colors.paper,
    borderWidth: 1,
    borderColor: colors.border,
    borderRadius: 18,
    padding: 14,
  },
  cardVisited: { opacity: 0.65 },
  top: { flexDirection: "row", alignItems: "flex-start", gap: 12 },
  linkArea: {
    flex: 1,
    flexDirection: "row",
    alignItems: "flex-start",
    gap: 12,
  },
  thumb: {
    width: 48,
    height: 48,
    borderRadius: 12,
    overflow: "hidden",
    backgroundColor: colors.soft,
    alignItems: "center",
    justifyContent: "center",
  },
  thumbImage: { width: "100%", height: "100%" },
  thumbIcon: { width: 28, height: 28 },
  text: { flex: 1, gap: 3 },
  title: {
    fontSize: 15,
    lineHeight: 20,
    fontWeight: "500",
    color: colors.foreground,
  },
  siteLine: { flexDirection: "row", alignItems: "center", gap: 6 },
  favicon: { width: 16, height: 16, borderRadius: 4 },
  site: { flex: 1, fontSize: 12, lineHeight: 16, color: colors.mutedStrong },
  description: { fontSize: 13, lineHeight: 18, color: colors.mutedStrong },
  footer: {
    flexDirection: "row",
    alignItems: "center",
    justifyContent: "space-between",
    height: 44,
    marginHorizontal: -14,
    marginBottom: -14,
    paddingLeft: 14,
    paddingRight: 10,
    borderTopWidth: 1,
    borderTopColor: colors.border,
  },
  visited: { flexDirection: "row", alignItems: "center", gap: 8, height: 44 },
  check: {
    width: 24,
    height: 24,
    borderRadius: 12,
    borderWidth: 1.5,
    borderColor: colors.mutedForeground,
    alignItems: "center",
    justifyContent: "center",
  },
  checkOn: { backgroundColor: colors.sage, borderColor: colors.sage },
  visitedLabel: {
    fontSize: 13,
    lineHeight: 16,
    fontWeight: "500",
    color: colors.mutedStrong,
  },
  heart: {
    width: 36,
    height: 36,
    alignItems: "center",
    justifyContent: "center",
  },
});
