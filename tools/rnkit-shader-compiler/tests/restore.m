#import <Metal/Metal.h>
#import <Foundation/Foundation.h>

int main(int argc, char **argv) {
    @autoreleasepool {
        if (argc != 2) return 2;
        id<MTLDevice> device=MTLCreateSystemDefaultDevice();
        if(!device){fprintf(stderr,"No Metal device\n"); return 3;}
        NSError *err=nil;
        NSString *file=[NSString stringWithUTF8String:argv[1]];
        NSString *source=[NSString stringWithContentsOfFile:file encoding:NSUTF8StringEncoding error:&err];
        if(!source){NSLog(@"%@",err);return 4;}
        id<MTLLibrary> library=[device newLibraryWithSource:source options:nil error:&err];
        if(!library){NSLog(@"%@",err);return 5;}
        MTLRenderPipelineDescriptor *desc=[[MTLRenderPipelineDescriptor alloc] init];
        for(NSString *name in library.functionNames){
            id<MTLFunction> fun=[library newFunctionWithName:name];
            if(fun.functionType == MTLFunctionTypeVertex) desc.vertexFunction=fun;
            if(fun.functionType == MTLFunctionTypeFragment) desc.fragmentFunction=fun;
        }
        MTLVertexDescriptor *attributes=[MTLVertexDescriptor vertexDescriptor];
        attributes.attributes[0].format=MTLVertexFormatFloat2;
        attributes.attributes[0].offset=0;
        attributes.attributes[0].bufferIndex=1;
        attributes.attributes[1].format=MTLVertexFormatFloat2;
        attributes.attributes[1].offset=8;
        attributes.attributes[1].bufferIndex=1;
        attributes.layouts[1].stride=16;
        desc.vertexDescriptor=attributes;
        desc.colorAttachments[0].pixelFormat=MTLPixelFormatBGRA8Unorm_sRGB;
        id<MTLRenderPipelineState> pipeline=[device newRenderPipelineStateWithDescriptor:desc error:&err];
        if(!pipeline){NSLog(@"%@",err);return 6;}
        printf("Metal pipeline on %s. Stages %s and %s\n",device.name.UTF8String,desc.vertexFunction.name.UTF8String,desc.fragmentFunction.name.UTF8String);
    }return 0;
}
