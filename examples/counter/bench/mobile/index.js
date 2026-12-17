// Identical independent counters to counter::home. Each local state write
// updates one label. The driver sends touches through the native root.
import React, {memo, useState} from "react";
import {AppRegistry, Pressable, StyleSheet, Text, View} from "react-native";

const ripple = {color: "#32000000"};
const Action = memo(({title, onPress, accent, feedback}) => (
  <Pressable accessibilityRole="button" accessibilityLabel={title}
      android_ripple={feedback === "ripple" ? ripple : null}
      onPress={onPress} style={[s.action,accent && s.accent]}>
    <Text style={[s.text,accent && s.light]}>{title}</Text>
  </Pressable>
));

function Counter({accent = false, feedback}) {
  const [value, setValue] = useState(0);
  const decrement = React.useCallback(() => setValue(n => n - 1), []);
  const increment = React.useCallback(() => setValue(n => n + 1), []);
  return <View style={s.row}>
    <Action feedback={feedback} title="−" accent={accent} onPress={decrement}/>
    <Text style={[s.text,s.value]}>{value}</Text>
    <Action feedback={feedback} title="+" accent={accent} onPress={increment}/>
  </View>;
}

function App({feedback = "flat"}) {
  if (__DEV__ || !global.nativeFabricUIManager || !global.HermesInternal) {
    throw new Error("Expected a production bundle on Fabric and Hermes");
  }
  return <View style={s.root}>
    <Counter feedback={feedback}/><Counter feedback={feedback}/><Counter accent feedback={feedback}/>
  </View>;
}

const s=StyleSheet.create({
  root: {flex:1,justifyContent:"center",alignItems:"center",gap:12,padding:4},
  row: {flexDirection:"row",alignItems:"center",gap:12},
  action: {width:48,height:48,alignItems:"center",justifyContent:"center"},
  value: {minWidth:36,textAlign:"center"},
  text: {fontSize:17,color:"#202232"},
  accent: {backgroundColor:"#2f55e6",borderRadius:14},
  light: {color:"white"},
});
AppRegistry.registerComponent("InputComparison", () => App);
